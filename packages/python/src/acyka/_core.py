"""One question, and everything that happens around it.

The generated methods are thin on purpose — they name a document and its
variables, and hand all of the interesting decisions here:

* **waiting exactly as long as the server asked.** Every answer carries
  ``X-RateLimit-Remaining`` and ``X-RateLimit-Reset``, and a 429 carries
  ``Retry-After``. A client that reads them sleeps the right amount; one that
  guesses either hammers the door or sleeps for no reason.
* **retrying only what is safe to retry.** A 429, and for a read a 5xx or a socket
  that never answered. A change is not sent twice when nobody can say whether the
  first one happened: that is how a post gets written twice.
* **refreshing once on a 401.** An access token lives an hour, so a long-running
  process will meet one expiring mid-request. One retry with a fresh token; a
  second 401 is a real refusal.
* **taking the answer out of its wrapping.** A caller asked for an anime's
  characters, not for ``data.anime.characters``.
* **turning a refusal into the right exception**, by the word it carries, or by the
  status when something in front of the API answered instead of it.
"""

from __future__ import annotations

import asyncio
import time
from collections.abc import Callable, Mapping
from dataclasses import dataclass
from typing import Any

import httpx

from .auth import Auth
from .errors import AcykaError, Unauthenticated, Unreachable, refusal, status_of

URL = "https://public-api.acyka.dev/graphql"


@dataclass(frozen=True, slots=True)
class Pace:
    """What the server said about the caller's minute."""

    limit: int | None = None
    remaining: int | None = None
    #: seconds until the window turns
    reset: int | None = None
    #: what the question cost, out of the 5000 one may
    cost: int | None = None


@dataclass(frozen=True, slots=True)
class Options:
    #: where the API is; only a test needs to change this
    url: str = URL
    timeout: float = 30.0
    #: how many times a retryable answer is retried; 0 turns it off entirely
    retries: int = 3
    #: the longest this will ever sleep on a 429 before raising, in seconds
    #:
    #: Without a ceiling, a client that has spent its minute and asked for a
    #: hundred pages sleeps the whole window inside one call — which looks
    #: exactly like a hang to whoever is waiting on it.
    max_wait: float = 65.0
    #: told after every answer, so a caller can watch its own budget
    on_pace: Callable[[Pace], None] | None = None
    headers: Mapping[str, str] | None = None


@dataclass(frozen=True, slots=True)
class Question:
    """One of the documents in ``documents.py``, and how to read its answer."""

    #: the operation's name, which is what an error says was asked
    name: str
    text: str
    #: the way down from ``data`` to the answer
    at: tuple[str, ...] = ()
    #: it changes something, so it is not sent again unless it was turned away
    change: bool = False
    #: no answer is an answer: ``None`` is handed over rather than raised
    maybe: bool = False
    #: the variables whose ``None`` means something, and is sent
    written: tuple[str, ...] = ()


def _number(headers: httpx.Headers, name: str) -> int | None:
    said = headers.get(name)
    if said is None:
        return None
    try:
        return int(said)
    except ValueError:
        return None


def _body(question: Question, variables: Mapping[str, Any] | None) -> dict[str, Any]:
    # ``None`` means "not given" and is dropped, so the server uses its own
    # default; ``0`` and ``False`` are answers and are sent.
    given = {
        name: value
        for name, value in (variables or {}).items()
        if value is not None or name in question.written
    }
    return {"query": question.text, "variables": given}


def _pace(response: httpx.Response) -> Pace:
    return Pace(
        limit=_number(response.headers, "x-ratelimit-limit"),
        remaining=_number(response.headers, "x-ratelimit-remaining"),
        reset=_number(response.headers, "x-ratelimit-reset"),
        cost=_number(response.headers, "x-query-cost"),
    )


def _answered(response: httpx.Response) -> dict[str, Any] | None:
    try:
        body = response.json()
    except ValueError:
        # A proxy's own 502 is html, and raising a JSON error there tells the
        # caller nothing about what happened.
        return None
    return body if isinstance(body, dict) else None


def _wrong(body: dict[str, Any] | None) -> tuple[str, dict[str, Any]] | None:
    """What a body says went wrong, or nothing if nothing did."""
    errors = (body or {}).get("errors")
    if not (isinstance(errors, list) and errors and isinstance(errors[0], dict)):
        return None
    detail = errors[0].get("extensions")
    return str(errors[0].get("message", "")), detail if isinstance(detail, dict) else {}


def _asked_to_wait(response: httpx.Response, detail: Mapping[str, Any], pace: Pace) -> int:
    asked = _number(response.headers, "retry-after")
    if asked is None and isinstance(detail.get("retryAfter"), int):
        asked = detail["retryAfter"]
    return asked if asked is not None else (pace.reset or 0)


def _backoff(attempt: int) -> float:
    return min(float(2**attempt) * 0.25, 4.0)


def _unwrap(question: Question, data: Any) -> Any:
    """The answer, out of the wrapping it came in."""
    here = data
    for depth, step in enumerate(question.at):
        here = here.get(step) if isinstance(here, dict) else None
        if here is not None:
            continue
        if question.maybe:
            return None
        raise _missing(question, depth)
    return here


def _missing(question: Question, depth: int) -> AcykaError:
    if depth == 0:
        said = "There is nothing by that name, or it is not for you to see."
        return refusal(404, said, {"code": "NOT_FOUND"}, question.name)
    # further in: something that is there and is not shown to whoever is asking
    where = ".".join(question.at[: depth + 1])
    detail = {"code": "NOT_ALLOWED", "field": where}
    return refusal(403, "They keep this to themselves.", detail, question.name)


def _bearer(token: str) -> dict[str, str]:
    """The header a token goes in. Nobody has none, and sends none."""
    return {"authorization": f"Bearer {token}"} if token else {}


class Core:
    """The synchronous transport."""

    def __init__(
        self,
        auth: Auth,
        options: Options | None = None,
        http: httpx.Client | None = None,
    ):
        self._auth = auth
        self._o = options or Options()
        self._own = http is None
        self._http = http or httpx.Client(timeout=self._o.timeout)

    def close(self) -> None:
        if self._own:
            self._http.close()

    def ask(self, question: Question, variables: Mapping[str, Any] | None = None) -> Any:
        body = _body(question, variables)
        # a change that may have happened already may not happen twice
        again = not question.change
        refreshed = False
        attempt = 0

        while True:
            headers = {
                "accept": "application/json",
                "user-agent": "acyka-py/1",
                **(self._o.headers or {}),
                **_bearer(self._auth.fresh()),
            }

            try:
                response = self._http.post(self._o.url, json=body, headers=headers)
            except httpx.HTTPError as cause:
                # Nothing answered. Worth one more go for the same reason a 5xx
                # is — a dropped socket during a deploy is a gap, not a refusal.
                if again and attempt < self._o.retries:
                    time.sleep(_backoff(attempt))
                    attempt += 1
                    continue
                raise Unreachable(question.name, cause) from cause

            pace = _pace(response)
            if self._o.on_pace:
                self._o.on_pace(pace)

            answered = _answered(response)
            said = _wrong(answered)
            if not response.is_error and said is None and answered is not None:
                return _unwrap(question, answered.get("data"))

            message, detail = said or ("", {})
            message = message or f"The API answered with HTTP {response.status_code}."
            status = status_of(detail, response.status_code)

            if status == 401 and not refreshed:
                refreshed = True
                self._auth.forget()
                try:
                    renewed = self._auth.fresh()
                except Exception:
                    renewed = ""
                if not renewed:
                    raise Unauthenticated(401, message, detail, question.name)
                continue

            asked = _asked_to_wait(response, detail, pace)
            if (status == 429 or (again and status >= 500)) and attempt < self._o.retries:
                # The server's own number rather than a guess: too little and it
                # is refused again, too much and the client sleeps for nothing.
                wait = float(max(1, asked)) if status == 429 else _backoff(attempt)
                if wait <= self._o.max_wait:
                    time.sleep(wait)
                    attempt += 1
                    continue

            raise refusal(status, message, detail, question.name, asked)


class AsyncCore:
    """The same transport, awaited.

    A second class rather than one with a flag, because every line that differs
    is a line that has to be awaited — and a client that pretended otherwise
    would block an event loop inside a sleep.
    """

    def __init__(
        self,
        auth: Auth,
        options: Options | None = None,
        http: httpx.AsyncClient | None = None,
    ):
        self._auth = auth
        self._o = options or Options()
        self._own = http is None
        self._http = http or httpx.AsyncClient(timeout=self._o.timeout)

    async def aclose(self) -> None:
        if self._own:
            await self._http.aclose()

    async def ask(self, question: Question, variables: Mapping[str, Any] | None = None) -> Any:
        body = _body(question, variables)
        # a change that may have happened already may not happen twice
        again = not question.change
        refreshed = False
        attempt = 0

        while True:
            headers = {
                "accept": "application/json",
                "user-agent": "acyka-py/1",
                **(self._o.headers or {}),
                **_bearer(await self._auth.afresh()),
            }

            try:
                response = await self._http.post(self._o.url, json=body, headers=headers)
            except httpx.HTTPError as cause:
                # Nothing answered. Worth one more go for the same reason a 5xx
                # is — a dropped socket during a deploy is a gap, not a refusal.
                if again and attempt < self._o.retries:
                    await asyncio.sleep(_backoff(attempt))
                    attempt += 1
                    continue
                raise Unreachable(question.name, cause) from cause

            pace = _pace(response)
            if self._o.on_pace:
                self._o.on_pace(pace)

            answered = _answered(response)
            said = _wrong(answered)
            if not response.is_error and said is None and answered is not None:
                return _unwrap(question, answered.get("data"))

            message, detail = said or ("", {})
            message = message or f"The API answered with HTTP {response.status_code}."
            status = status_of(detail, response.status_code)

            if status == 401 and not refreshed:
                refreshed = True
                self._auth.forget()
                try:
                    renewed = await self._auth.afresh()
                except Exception:
                    renewed = ""
                if not renewed:
                    raise Unauthenticated(401, message, detail, question.name)
                continue

            asked = _asked_to_wait(response, detail, pace)
            if (status == 429 or (again and status >= 500)) and attempt < self._o.retries:
                # The server's own number rather than a guess: too little and it
                # is refused again, too much and the client sleeps for nothing.
                wait = float(max(1, asked)) if status == 429 else _backoff(attempt)
                if wait <= self._o.max_wait:
                    await asyncio.sleep(wait)
                    attempt += 1
                    continue

            raise refusal(status, message, detail, question.name, asked)
