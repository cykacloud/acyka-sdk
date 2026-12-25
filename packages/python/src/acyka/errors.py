"""One exception to a refusal, out of the closed list the server keeps.

Every refusal is a sentence somebody can read and a word a program can switch on:
``This token cannot read lists.`` and ``MISSING_SCOPE``. Catch the class you can do
something about; show or log the sentence; follow ``docs`` when neither is enough.
"""

from __future__ import annotations

from collections.abc import Mapping
from typing import Any


class AcykaError(Exception):
    """Anything the API refused, or could not be asked."""

    def __init__(
        self,
        status: int,
        message: str,
        detail: Mapping[str, Any],
        operation: str,
    ) -> None:
        super().__init__(message)
        #: the sentence, in English
        self.message = message
        #: the word: ``NOT_FOUND``, ``MISSING_SCOPE``, ``RATE_LIMITED``…
        self.code: str = str(detail.get("code") or "")
        #: the HTTP status that goes with it, 0 when nothing answered
        self.status = status
        #: what came beside the sentence: the scope, the field, the seconds
        self.detail = detail
        #: the method that was refused, for a log that has to be read six months later
        self.operation = operation

    @property
    def docs(self) -> str | None:
        """The page on acyka.dev that explains this refusal."""
        page = self.detail.get("docs")
        return page if isinstance(page, str) else None

    def __str__(self) -> str:
        return f"{self.message} ({self.code or self.status}, asking for {self.operation})"


class Unauthenticated(AcykaError):
    """No token, one that has expired, or one whose application was switched off."""


class NotAllowed(AcykaError):
    """The person may not do this, or keeps what was asked for to themselves."""


class MissingScope(NotAllowed):
    """The token is good and does not carry what this needs.

    **Refreshing will not help**: the new token carries the same permissions. Ask
    the person again, with ``scope`` added.
    """

    @property
    def scope(self) -> str | None:
        """The permission that was missing."""
        named = self.detail.get("scope")
        return named if isinstance(named, str) else None


class NotFound(AcykaError):
    """There is nothing there, or there is and it is not for whoever is asking."""


class Invalid(AcykaError):
    """The question is wrong or costs too much, or one of its values is wrong.

    ``detail["field"]`` says which value, where it is one.
    """


class RateLimited(AcykaError):
    """The minute is spent.

    The client waits by itself, so this arrives only when the retries have run out
    or the wait is longer than ``max_wait``.
    """

    def __init__(
        self,
        status: int,
        message: str,
        detail: Mapping[str, Any],
        operation: str,
        retry_after: int,
    ) -> None:
        super().__init__(status, message, detail, operation)
        #: seconds until it is worth asking again
        self.retry_after = retry_after


class ServerError(AcykaError):
    """Something broke on our side, or in front of it."""


class Unreachable(AcykaError):
    """Nothing answered: a socket, a timeout, a proxy."""

    def __init__(self, operation: str, cause: BaseException) -> None:
        super().__init__(0, "The API did not answer.", {"code": "UNREACHABLE"}, operation)
        self.__cause__ = cause


#: the status each word goes out under
_STATUS = {
    "UNAUTHENTICATED": 401,
    "MISSING_SCOPE": 403,
    "NOT_ALLOWED": 403,
    "NOT_FOUND": 404,
    "INVALID": 400,
    "BAD_QUERY": 400,
    "TOO_EXPENSIVE": 400,
    "RATE_LIMITED": 429,
    "INTERNAL": 500,
}


def status_of(detail: Mapping[str, Any], http: int) -> int:
    """What a word stands for, and the answer's own status when there is no word."""
    return _STATUS.get(str(detail.get("code")), http if http >= 400 else 502)


def refusal(
    status: int,
    message: str,
    detail: Mapping[str, Any],
    operation: str,
    retry_after: int = 0,
) -> AcykaError:
    if status == 429:
        return RateLimited(status, message, detail, operation, retry_after)
    kind: type[AcykaError] = AcykaError
    if status in (400, 422):
        kind = Invalid
    elif status == 401:
        kind = Unauthenticated
    elif status == 403:
        kind = MissingScope if detail.get("code") == "MISSING_SCOPE" else NotAllowed
    elif status == 404:
        kind = NotFound
    elif status >= 500:
        kind = ServerError
    return kind(status, message, detail, operation)
