<!-- Generated: the words are the same for all six, and the code is out of samples/. -->

# acyka

The [Acyka](https://acyka.cc) API for Python: the anime catalogue, public profiles, and the lists and posts of whoever signed in to your application.

**[acyka.dev](https://acyka.dev)** has the guides, the reference and a sandbox.

```bash
pip install acyka
```

Python 3.11 or newer. One dependency, `httpx`.

## Start

The catalogue and public profiles answer with no keys at all, 60 times a minute from one address:

```python
from acyka import Acyka

with Acyka() as acyka:
    anime = acyka.anime(shikimori_id=52991)
    print(anime.name, anime.episodes)
```

For an application of your own, make one at [console.acyka.dev](https://console.acyka.dev) and take its id and secret. Its minute is counted apart from everybody else's, and is 300.

```python
import os

from acyka import Acyka

with Acyka(os.environ["ACYKA_ID"], os.environ["ACYKA_SECRET"]) as acyka:
    anime = acyka.anime(shikimori_id=52991)
    print(anime.name, anime.year, anime.score.value)
```

This is your application by itself. It can read the catalogue and public profiles (`catalog:read`, `people:read`); everything else is about a person, and needs one to sign in. The token is asked for when it is first needed and again when it runs out.

## A list to its end

```python
for anime in acyka.catalog_all(genres=["Drama"], min_score=8):
    print(anime.name)

# or a page by hand: ``next`` goes back as ``after``
page = acyka.catalog(genres=["Drama"], first=20)
if page.next:
    page = acyka.catalog(genres=["Drama"], first=20, after=page.next)
```

## Awaited

`AsyncAcyka` is the same client with the same methods, awaited.

```python
from acyka import AsyncAcyka


async def main() -> None:
    async with AsyncAcyka(os.environ["ACYKA_ID"], os.environ["ACYKA_SECRET"]) as acyka:
        anime = await acyka.anime(shikimori_id=52991)
        async for one in acyka.catalog_all(genres=["Drama"]):
            print(one.name)
```

## Somebody signs in

```python
from acyka import authorize_url, exchange_code, pkce

redirect_uri = "https://example.com/callback"

# 1. before you send them: keep ``pair.verifier`` and ``state`` in the session
pair = pkce()
url, state = authorize_url(
    client_id=client_id,
    redirect_uri=redirect_uri,
    challenge=pair.challenge,
    scopes=["profile", "lists:read", "lists:write", "offline_access"],
)

# 2. when they come back, and ``state`` is the one you kept
tokens = exchange_code(
    client_id=client_id,
    client_secret=client_secret,
    code=code,
    redirect_uri=redirect_uri,
    verifier=pair.verifier,
)
```

`offline_access` is what lets you act when they are not there. Without it the sign-in lasts an hour.

## Act for them

```python
theirs = Acyka(client_id, client_secret, tokens=tokens, on_tokens=save)

me = theirs.viewer()
anime = theirs.anime(shikimori_id=52991)

theirs.set_status(anime_id=anime.id, status="WATCHING")
theirs.set_progress(anime_id=anime.id, episode=4)
theirs.rate(anime_id=anime.id, score=9)
```

**Keep what you are handed.** The refresh token changes every time the access token is renewed, and using an old one signs the person out. Requests that notice the same expiry together renew it once.

## Something with no browser

A television or a terminal shows a code, and the person types it on their phone.

```python
from acyka import Acyka, await_device, start_device

started = start_device(client_id=client_id, scopes=["profile", "lists:read"])
print(f"open {started.verification_uri} and type {started.user_code}")

tokens = await_device(
    client_id=client_id,
    device_code=started.device_code,
    interval=started.interval,
)
theirs = Acyka(client_id, tokens=tokens)
```

## When it says no

```python
from acyka import AcykaError, MissingScope, NotFound

try:
    theirs.list(code="abc")
except NotFound:
    print("no such list, or it is not theirs to see")
except MissingScope as err:
    print("ask them again, with", err.scope)
except AcykaError as err:
    print(err.code, err.message, err.docs)
```

Each refusal is a type of its own: `err.code` is a word to switch on, `err.message` a sentence to read, `err.docs` the page about it.

## Its own pace

Every answer says how much of the minute is left. The client reads it: after a 429 it waits exactly as long as it was asked to and tries again. A 5xx or a dropped connection is retried for a question and never for a change, because the change may have happened. A wait longer than the limit is a `RateLimited`.

```python
from acyka import Options

acyka = Acyka(
    client_id,
    client_secret,
    options=Options(
        retries=3,  # 0 turns it off
        max_wait=65,  # a longer wait is a RateLimited instead
        on_pace=lambda pace: gauge(pace.remaining),
    ),
)
```

## Webhooks

Add an address to your application in the console, and hear about things instead of asking.

```python
import os
from collections.abc import Mapping

from acyka import BadSignature, EpisodeAired, verify


def receive(body: bytes, headers: Mapping[str, str]) -> int:
    try:
        delivery = verify(
            body=body,  # as it came, before any parsing
            signature=headers.get("X-Acyka-Signature"),
            secret=os.environ["ACYKA_WEBHOOK_SECRET"],
        )
    except BadSignature:
        return 400
    if isinstance(delivery.data, EpisodeAired):
        print("episode", delivery.data.episode, "of", delivery.data.shikimori_id)
    return 204
```

It signs over the raw bytes, compares in constant time, and turns away a delivery older than five minutes, so one that was overheard cannot be sent again.

## A question of your own

The API is GraphQL, and the methods are the questions people ask most. `ask` sends any other that [the schema](https://acyka.dev/en/api) allows.

```python
data = acyka.ask(
    "query Watch($id: Int!) { anime(shikimoriId: $id) { name(lang: EN) episodes } }",
    {"id": 52991},
)
```

## Names

The schema writes `shikimoriId` and this library `shikimori_id`, as Python does.

## Licence

MIT.
