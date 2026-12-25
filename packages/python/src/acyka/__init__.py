"""``acyka``: the Acyka API for Python.

::

    from acyka import Acyka

    # your application by itself: the catalogue and public profiles
    with Acyka(client_id, client_secret) as acyka:
        anime = acyka.anime(shikimori_id=52991)
        for found in acyka.catalog_all(genres=["Drama"], min_score=8):
            print(found.name)

    # a person who signed in, with a token that renews itself
    theirs = Acyka(client_id, client_secret, tokens=tokens, on_tokens=save)
    theirs.set_status(anime_id=anime.id, status="WATCHING")

The methods are generated from the public schema and called what it calls them.
``acyka.ask`` sends a question of your own, and :class:`AsyncAcyka` is the same client,
awaited. The rest is written by hand: the token that renews itself, the waiting the
server asks for, the walk through the pages, and one exception to a refusal.

Documentation: https://acyka.dev
"""

from __future__ import annotations

from collections.abc import Iterable, Mapping
from typing import Any

import httpx

from ._core import AsyncCore, Core, Options, Pace, Question
from .auth import (
    ACYKA,
    NATIVE,
    Anonymous,
    AppOnly,
    Auth,
    BearerToken,
    DeviceStart,
    Endpoints,
    Keeper,
    Pkce,
    Tokens,
    UserToken,
    authorize_url,
    await_device,
    exchange_code,
    pkce,
    start_device,
)
from .errors import (
    AcykaError,
    Invalid,
    MissingScope,
    NotAllowed,
    NotFound,
    RateLimited,
    ServerError,
    Unauthenticated,
    Unreachable,
)
from .methods import AsyncMethods, Methods
from .models import *  # noqa: F401,F403
from .models import EVENTS, SCOPES, Page
from .webhooks import BadSignature, Delivery, verify

__version__ = "1.2.1"


def _holder(
    client_id: str | None,
    client_secret: str | None,
    scopes: Iterable[str],
    tokens: Tokens | None,
    on_tokens: Keeper | None,
    token: str | None,
    endpoints: Endpoints,
) -> Auth:
    if token is not None:
        return BearerToken(token)
    if client_id is not None and tokens is not None:
        return UserToken(client_id, tokens, client_secret, on_tokens, endpoints)
    if client_id is not None and client_secret is not None:
        return AppOnly(client_id, client_secret, scopes, endpoints)
    if client_id is None and client_secret is None and tokens is None:
        return Anonymous()
    raise TypeError("say who is asking: client_id and client_secret, tokens, or a token")


def _question(text: str, variables: Mapping[str, Any] | None) -> Question:
    # anything that mentions a mutation is taken for one, and not sent twice; and a
    # ``None`` in a question of your own is a null you wrote
    return Question(
        name="ask", text=text, change="mutation" in text, written=tuple(variables or ())
    )


class Acyka(Methods):
    """The Acyka API. Say who is asking in one of five ways.

    * ``Acyka()``: nobody. The catalogue and public profiles, 60 questions a minute from
      one address.
    * ``Acyka(client_id, client_secret)``: your application by itself, for a bot, a
      script, anything with no person in it. It can hold ``catalog:read`` and
      ``people:read``; the rest is about somebody.
    * ``Acyka(client_id, client_secret, tokens=…, on_tokens=…)``: a person who signed
      in. The token is renewed when it runs out, and ``on_tokens`` is told: **store what
      it is handed**, because the refresh token changes each time and an old one signs
      the person out.
    * ``Acyka(token=…)``: a token you got some other way. When it runs out, it has run
      out.
    * ``Acyka(auth=…)``: your own way to hold a token.
    """

    def __init__(
        self,
        client_id: str | None = None,
        client_secret: str | None = None,
        *,
        scopes: Iterable[str] = (),
        tokens: Tokens | None = None,
        on_tokens: Keeper | None = None,
        token: str | None = None,
        auth: Auth | None = None,
        options: Options | None = None,
        endpoints: Endpoints = ACYKA,
        http: httpx.Client | None = None,
    ) -> None:
        self.auth = auth or _holder(
            client_id, client_secret, scopes, tokens, on_tokens, token, endpoints
        )
        self.core = Core(self.auth, options, http)
        super().__init__(self.core)

    def ask(self, text: str, variables: Mapping[str, Any] | None = None) -> dict[str, Any]:
        """A question of your own, answered with its whole ``data``.

        Any GraphQL the schema allows. An answer with an error in it is raised, not
        returned.
        """
        said: dict[str, Any] = self.core.ask(_question(text, variables), variables)
        return said

    def close(self) -> None:
        self.core.close()

    def __enter__(self) -> Acyka:
        return self

    def __exit__(self, *_: Any) -> None:
        self.close()


class AsyncAcyka(AsyncMethods):
    """The same client, awaited. It is made the same way."""

    def __init__(
        self,
        client_id: str | None = None,
        client_secret: str | None = None,
        *,
        scopes: Iterable[str] = (),
        tokens: Tokens | None = None,
        on_tokens: Keeper | None = None,
        token: str | None = None,
        auth: Auth | None = None,
        options: Options | None = None,
        endpoints: Endpoints = ACYKA,
        http: httpx.AsyncClient | None = None,
    ) -> None:
        self.auth = auth or _holder(
            client_id, client_secret, scopes, tokens, on_tokens, token, endpoints
        )
        self.core = AsyncCore(self.auth, options, http)
        super().__init__(self.core)

    async def ask(self, text: str, variables: Mapping[str, Any] | None = None) -> dict[str, Any]:
        """A question of your own, answered with its whole ``data``.

        Any GraphQL the schema allows. An answer with an error in it is raised, not
        returned.
        """
        said: dict[str, Any] = await self.core.ask(_question(text, variables), variables)
        return said

    async def aclose(self) -> None:
        await self.core.aclose()

    async def __aenter__(self) -> AsyncAcyka:
        return self

    async def __aexit__(self, *_: Any) -> None:
        await self.aclose()


__all__ = [
    "ACYKA",
    "Acyka",
    "AcykaError",
    "AppOnly",
    "AsyncAcyka",
    "Auth",
    "BadSignature",
    "BearerToken",
    "Delivery",
    "DeviceStart",
    "Endpoints",
    "EVENTS",
    "Invalid",
    "Keeper",
    "MissingScope",
    "NATIVE",
    "NotAllowed",
    "NotFound",
    "Options",
    "Pace",
    "Page",
    "Pkce",
    "RateLimited",
    "SCOPES",
    "ServerError",
    "Tokens",
    "Unauthenticated",
    "Unreachable",
    "UserToken",
    "authorize_url",
    "await_device",
    "exchange_code",
    "pkce",
    "start_device",
    "verify",
]
