<!-- Generated: the words are the same for all six, and the code is out of samples/. -->

# acyka

The [Acyka](https://acyka.cc) API for Rust: the anime catalogue, public profiles, and the lists and posts of whoever signed in to your application.

**[acyka.dev](https://acyka.dev)** has the guides, the reference and a sandbox.

```toml
[dependencies]
acyka = "1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

Rust 1.75 or newer. TLS is rustls; `default-features = false, features = ["native-tls"]` takes the system's.

## Start

The catalogue and public profiles answer with no keys at all, 60 times a minute from one address:

```rust
use acyka::Acyka;

#[tokio::main]
async fn main() -> acyka::Result<()> {
    let anime = Acyka::anonymous().anime().shikimori_id(52991).await?;
    println!("{} {:?}", anime.name, anime.episodes);
    Ok(())
}
```

For an application of your own, make one at [console.acyka.dev](https://console.acyka.dev) and take its id and secret. Its minute is counted apart from everybody else's, and is 300.

```rust
use acyka::Acyka;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let acyka = Acyka::new(std::env::var("ACYKA_ID")?, std::env::var("ACYKA_SECRET")?);

    let anime = acyka.anime().shikimori_id(52991).await?;
    println!("{} {:?} {:?}", anime.name, anime.year, anime.score.value);
    Ok(())
}
```

This is your application by itself. It can read the catalogue and public profiles (`catalog:read`, `people:read`); everything else is about a person, and needs one to sign in. The token is asked for when it is first needed and again when it runs out.

## A list to its end

```rust
use futures_util::TryStreamExt;

let mut dramas = acyka.catalog().genres(["Drama"]).min_score(8.0).stream();
while let Some(anime) = dramas.try_next().await? {
    println!("{}", anime.name);
}

// or a page by hand: `next` goes back as `after`
let page = acyka.catalog().genres(["Drama"]).first(20).await?;
if let Some(next) = page.next {
    acyka
        .catalog()
        .genres(["Drama"])
        .first(20)
        .after(next)
        .await?;
}
```

## Somebody signs in

```rust
use acyka::auth::{authorize_url, exchange_code, pkce, Endpoints};

let redirect_uri = "https://example.com/callback";
let acyka = Endpoints::default();

// 1. before you send them: keep `pair.verifier` and `state` in the session
let pair = pkce();
let scopes = ["profile", "lists:read", "lists:write", "offline_access"];
let (url, state) = authorize_url(
    client_id,
    redirect_uri,
    &scopes,
    &pair.challenge,
    None,
    &acyka,
);

// 2. when they come back, and `state` is the one you kept
let secret = Some(client_secret);
let tokens = exchange_code(
    client_id,
    secret,
    code,
    redirect_uri,
    &pair.verifier,
    &acyka,
)
.await?;
```

`offline_access` is what lets you act when they are not there. Without it the sign-in lasts an hour.

## Act for them

```rust
use acyka::{Acyka, UserToken};

let auth = UserToken::new(client_id, tokens)
    .secret(client_secret)
    .keep(save);
let theirs = Acyka::with(auth);

let me = theirs.viewer().await?;
let anime = theirs.anime().shikimori_id(52991).await?;

theirs.set_status(&anime.id, "WATCHING").await?;
theirs.set_progress(&anime.id, 4).await?;
theirs.rate(&anime.id, 9).await?;
```

**Keep what you are handed.** The refresh token changes every time the access token is renewed, and using an old one signs the person out. Requests that notice the same expiry together renew it once.

## Something with no browser

A television or a terminal shows a code, and the person types it on their phone.

```rust
use acyka::auth::{await_device, start_device, Endpoints};
use acyka::{Acyka, UserToken};

let acyka = Endpoints::default();
let started = start_device(client_id, None, &["profile", "lists:read"], &acyka).await?;
println!(
    "open {} and type {}",
    started.verification_uri, started.user_code
);

let code = &started.device_code;
let tokens = await_device(client_id, None, code, started.interval, &acyka).await?;
let theirs = Acyka::with(UserToken::new(client_id, tokens));
```

## When it says no

```rust
use acyka::Error;

match theirs.list("abc").await {
    Ok(list) => println!("{} anime", list.size),
    Err(Error::NotFound(_)) => println!("no such list, or it is not theirs to see"),
    Err(err @ Error::MissingScope(_)) => println!("ask them again, with {:?}", err.scope()),
    Err(err) => println!("{err}, see {:?}", err.docs()),
}
```

Each refusal is a type of its own: `err.code()` is a word to switch on, printing it gives a sentence, and `err.docs()` the page about it.

## Its own pace

Every answer says how much of the minute is left. The client reads it: after a 429 it waits exactly as long as it was asked to and tries again. A 5xx or a dropped connection is retried for a question and never for a change, because the change may have happened. A wait longer than the limit is a `Error::RateLimited`.

```rust
use acyka::{Acyka, Options};

let acyka = Acyka::new(client_id, client_secret).options(Options {
    retries: 3,                        // 0 turns it off
    max_wait: Duration::from_secs(65), // a longer wait is a RateLimited instead
    ..Options::default()
});
println!("{:?} left this minute", acyka.pace().remaining);
```

## Webhooks

Add an address to your application in the console, and hear about things instead of asking.

```rust
use acyka::webhooks::verify;
use acyka::Event;

/// `body` is the bytes as they came, before any parsing; `signature` is the
/// `X-Acyka-Signature` header.
pub fn receive(body: &[u8], signature: Option<&str>, secret: &str) -> u16 {
    let Ok(delivery) = verify(body, signature, secret) else {
        return 400;
    };
    if let Event::EpisodeAired(aired) = delivery.event {
        println!("episode {} of {}", aired.episode, aired.shikimori_id);
    }
    204
}
```

It signs over the raw bytes, compares in constant time, and turns away a delivery older than five minutes, so one that was overheard cannot be sent again.

## A question of your own

The API is GraphQL, and the methods are the questions people ask most. `ask` sends any other that [the schema](https://acyka.dev/en/api) allows.

```rust
use serde_json::{json, Value};

let question = "query Watch($id: Int!) { anime(shikimoriId: $id) { name(lang: EN) episodes } }";
let variables = acyka::Variables::from_iter([("id".to_owned(), json!(52991))]);
let data: Value = acyka.ask(question, variables).await?;
```

## Names

The schema writes `shikimoriId` and this crate `shikimori_id`, as Rust does. What a question needs is an argument, what it can be given besides is a method, and nothing is asked until it is awaited.

## Licence

MIT.
