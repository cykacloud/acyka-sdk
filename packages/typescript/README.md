<!-- Generated: the words are the same for all six, and the code is out of samples/. -->

# @acyka/api

The [Acyka](https://acyka.cc) API for TypeScript: the anime catalogue, public profiles, and the lists and posts of whoever signed in to your application.

**[acyka.dev](https://acyka.dev)** has the guides, the reference and a sandbox.

```bash
bun add @acyka/api   # or npm, pnpm, yarn
```

No dependencies. Works wherever there is `fetch` and `crypto.subtle`: Node 20+, Bun, Deno, Cloudflare Workers and browsers.

## Start

The catalogue and public profiles answer with no keys at all, 60 times a minute from one address:

```typescript
import { Acyka } from '@acyka/api';

const acyka = new Acyka();
const anime = await acyka.anime({ shikimoriId: 52991 });
console.log(anime.name, anime.episodes);
```

For an application of your own, make one at [console.acyka.dev](https://console.acyka.dev) and take its id and secret. Its minute is counted apart from everybody else's, and is 300.

```typescript
import { Acyka } from '@acyka/api';

const acyka = new Acyka({
  clientId: process.env.ACYKA_ID!,
  clientSecret: process.env.ACYKA_SECRET!
});

const anime = await acyka.anime({ shikimoriId: 52991 });
console.log(anime.name, anime.year, anime.score.value);
```

This is your application by itself. It can read the catalogue and public profiles (`catalog:read`, `people:read`); everything else is about a person, and needs one to sign in. The token is asked for when it is first needed and again when it runs out.

## A list to its end

```typescript
for await (const anime of acyka.catalogAll({ genres: ['Drama'], minScore: 8 })) {
  console.log(anime.name);
}

// or a page by hand: `next` goes back as `after`
const page = await acyka.catalog({ genres: ['Drama'], first: 20 });
const more = page.next && (await acyka.catalog({ genres: ['Drama'], first: 20, after: page.next }));
```

## Somebody signs in

```typescript
import { authorizeUrl, exchangeCode, pkce } from '@acyka/api';

const redirectUri = 'https://example.com/callback';

// 1. before you send them: keep `verifier` and `state` in the session
const { verifier, challenge } = await pkce();
const state = crypto.randomUUID();
const url = authorizeUrl({
  clientId, redirectUri, challenge, state,
  scopes: ['profile', 'lists:read', 'lists:write', 'offline_access']
});

// 2. when they come back, and `state` is the one you kept
const tokens = await exchangeCode({ clientId, clientSecret, code, redirectUri, verifier });
```

`offline_access` is what lets you act when they are not there. Without it the sign-in lasts an hour.

## Act for them

```typescript
const theirs = new Acyka({ clientId, clientSecret, tokens, onTokens: save });

const me = await theirs.viewer();
const anime = await theirs.anime({ shikimoriId: 52991 });

await theirs.setStatus({ animeId: anime.id, status: 'WATCHING' });
await theirs.setProgress({ animeId: anime.id, episode: 4 });
await theirs.rate({ animeId: anime.id, score: 9 });
```

**Keep what you are handed.** The refresh token changes every time the access token is renewed, and using an old one signs the person out. Requests that notice the same expiry together renew it once.

## Something with no browser

A television or a terminal shows a code, and the person types it on their phone.

```typescript
import { Acyka, awaitDevice, startDevice } from '@acyka/api';

const started = await startDevice({ clientId, scopes: ['profile', 'lists:read'] });
console.log(`open ${started.verification_uri} and type ${started.user_code}`);

const tokens = await awaitDevice({
  clientId, deviceCode: started.device_code, interval: started.interval
});
const theirs = new Acyka({ clientId, tokens });
```

## When it says no

```typescript
import { AcykaError, MissingScope, NotFound } from '@acyka/api';

try {
  await theirs.list({ code: 'abc' });
} catch (err) {
  if (err instanceof NotFound) {
    console.log('no such list, or it is not theirs to see');
  } else if (err instanceof MissingScope) {
    console.log('ask them again, with', err.scope);
  } else if (err instanceof AcykaError) {
    console.log(err.code, err.message, err.docs);
  } else throw err;
}
```

Each refusal is a type of its own: `err.code` is a word to switch on, `err.message` a sentence to read, `err.docs` the page about it.

## Its own pace

Every answer says how much of the minute is left. The client reads it: after a 429 it waits exactly as long as it was asked to and tries again. A 5xx or a dropped connection is retried for a question and never for a change, because the change may have happened. A wait longer than the limit is a `RateLimited`.

```typescript
const acyka = new Acyka({
  clientId, clientSecret,
  retries: 3, // 0 turns it off
  maxWait: 65_000, // a longer wait is a RateLimited instead
  onPace: ({ remaining }) => gauge(remaining)
});
```

## Webhooks

Add an address to your application in the console, and hear about things instead of asking.

```typescript
import { BadSignature, verify } from '@acyka/api';

export async function POST(request: Request): Promise<Response> {
  try {
    const delivery = await verify({
      body: await request.text(), // as it came, before any parsing
      signature: request.headers.get('x-acyka-signature'),
      secret: process.env.ACYKA_WEBHOOK_SECRET!
    });
    if (delivery.type === 'episode.aired') {
      console.log('episode', delivery.data.episode, 'of', delivery.data.shikimoriId);
    }
    return new Response(null, { status: 204 });
  } catch (err) {
    if (err instanceof BadSignature) return new Response(null, { status: 400 });
    throw err;
  }
}
```

It signs over the raw bytes, compares in constant time, and turns away a delivery older than five minutes, so one that was overheard cannot be sent again.

## A question of your own

The API is GraphQL, and the methods are the questions people ask most. `ask` sends any other that [the schema](https://acyka.dev/en/api) allows.

```typescript
const data = await acyka.ask<{ anime: { name: string; episodes: number | null } | null }>(
  `query Watch($id: Int!) { anime(shikimoriId: $id) { name(lang: EN) episodes } }`,
  { id: 52991 }
);
```

## Licence

MIT.
