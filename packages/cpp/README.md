<!-- Generated: the words are the same for all six, and the code is out of samples/. -->

# acyka for C++

The [Acyka](https://acyka.cc) API for C++: the anime catalogue, public profiles, and the lists and posts of whoever signed in to your application.

**[acyka.dev](https://acyka.dev)** has the guides, the reference and a sandbox.

```cmake
include(FetchContent)
FetchContent_Declare(acyka URL https://acyka.dev/packages/cpp/acyka-1.2.0.tar.gz)
FetchContent_MakeAvailable(acyka)

target_link_libraries(your_app PRIVATE acyka::acyka)
```

C++20, header-only. It brings nlohmann/json, found if your project has it and fetched if not, and libcurl to send with.

## Start

The catalogue and public profiles answer with no keys at all, 60 times a minute from one address:

```cpp
#include <iostream>

#include <acyka/acyka.hpp>

int main() {
    acyka::client client;
    const auto anime = client.anime({.shikimori_id = 52991});
    std::cout << anime.name << ' ' << anime.episodes.value_or(0) << '\n';
}
```

For an application of your own, make one at [console.acyka.dev](https://console.acyka.dev) and take its id and secret. Its minute is counted apart from everybody else's, and is 300.

```cpp
#include <cstdlib>
#include <iostream>

#include <acyka/acyka.hpp>

int main() {
    acyka::client client{std::getenv("ACYKA_ID"), std::getenv("ACYKA_SECRET")};

    const auto anime = client.anime({.shikimori_id = 52991});
    std::cout << anime.name << ' ' << anime.year.value_or(0) << '\n';
}
```

This is your application by itself. It can read the catalogue and public profiles (`catalog:read`, `people:read`); everything else is about a person, and needs one to sign in. The token is asked for when it is first needed and again when it runs out.

## A list to its end

```cpp
for (const auto& anime : client.catalog_all({.genres = {{"Drama"}}, .min_score = 8})) {
    std::cout << anime.name << '\n';
}

// or a page by hand: `next` goes back as `after`
auto page = client.catalog({.genres = {{"Drama"}}, .first = 20});
if (page.next) page = client.catalog({.genres = {{"Drama"}}, .first = 20, .after = page.next});
```

## Somebody signs in

```cpp
const std::string redirect_uri = "https://example.com/callback";
acyka::curl_transport http;

// 1. before you send them: keep `pair.verifier` and `asked.state` in the session
const auto pair = acyka::pkce();
const auto asked = acyka::authorize_url(
    client_id, redirect_uri, {"profile", "lists:read", "lists:write", "offline_access"},
    pair.challenge);

// 2. when they come back, and `state` is the one you kept
const auto tokens = acyka::exchange_code(http, client_id, client_secret, code, redirect_uri,
                                         pair.verifier);
```

`offline_access` is what lets you act when they are not there. Without it the sign-in lasts an hour.

## Act for them

```cpp
acyka::client theirs{client_id, tokens, client_secret, save};

const auto me = theirs.viewer();
const auto anime = theirs.anime({.shikimori_id = 52991});

theirs.set_status(anime.id, "WATCHING");
theirs.set_progress(anime.id, 4);
theirs.rate(anime.id, 9);
```

**Keep what you are handed.** The refresh token changes every time the access token is renewed, and using an old one signs the person out. Requests that notice the same expiry together renew it once.

## Something with no browser

A television or a terminal shows a code, and the person types it on their phone.

```cpp
acyka::curl_transport http;
const auto started = acyka::start_device(http, client_id, std::nullopt, {"profile", "lists:read"});
std::cout << "open " << started.verification_uri << " and type " << started.user_code << '\n';

const auto tokens = acyka::await_device(http, client_id, std::nullopt, started.device_code,
                                        started.interval);
acyka::client theirs{client_id, tokens};
```

## When it says no

```cpp
try {
    theirs.list("abc");
} catch (const acyka::not_found&) {
    std::cout << "no such list, or it is not theirs to see\n";
} catch (const acyka::missing_scope& refused) {
    std::cout << "ask them again, with " << refused.scope().value_or("?") << '\n';
} catch (const acyka::error& refused) {
    std::cout << refused.what() << ", see " << refused.docs().value_or("") << '\n';
}
```

Each refusal is a type of its own: `code()` is a word to switch on, `message()` a sentence to read, `docs()` the page about it, and `what()` all of it for a log.

## Its own pace

Every answer says how much of the minute is left. The client reads it: after a 429 it waits exactly as long as it was asked to and tries again. A 5xx or a dropped connection is retried for a question and never for a change, because the change may have happened. A wait longer than the limit is a `rate_limited`.

```cpp
acyka::options settings;
settings.retries = 3;                          // 0 turns it off
settings.max_wait = std::chrono::seconds(65);  // a longer wait is a rate_limited instead
settings.on_pace = [&](const acyka::pace& seen) { gauge(seen.remaining); };

acyka::client client{client_id, client_secret, {}, settings};
```

## Webhooks

Add an address to your application in the console, and hear about things instead of asking.

```cpp
#include <iostream>
#include <string>

#include <acyka/acyka.hpp>

/// `body` is the bytes as they came, before any parsing; `signature` is the
/// `X-Acyka-Signature` header.
int receive(const std::string& body, const std::string& signature, const std::string& secret) {
    try {
        const auto delivery = acyka::verify(body, signature, secret);
        if (const auto* aired = std::get_if<acyka::EpisodeAired>(&delivery.data)) {
            std::cout << "episode " << aired->episode << " of " << aired->shikimori_id << '\n';
        }
        return 204;
    } catch (const acyka::bad_signature&) {
        return 400;
    }
}
```

It signs over the raw bytes, compares in constant time, and turns away a delivery older than five minutes, so one that was overheard cannot be sent again.

## A question of your own

The API is GraphQL, and the methods are the questions people ask most. `ask` sends any other that [the schema](https://acyka.dev/en/api) allows.

```cpp
const auto data = client.ask(
    "query Watch($id: Int!) { anime(shikimoriId: $id) { name(lang: EN) episodes } }",
    {{"id", 52991}});
std::cout << data.at("anime").at("name") << '\n';
```

## Your own HTTP client

libcurl is one way to send a request. Write another, and `-DACYKA_WITH_CURL=OFF` leaves libcurl out.

```cpp
class my_transport : public acyka::http_transport {
 public:
    acyka::http_response send(const acyka::http_request& request) override {
        // send it with what you have; throw `acyka::unreachable` when nothing answers
        throw acyka::unreachable(request.url, "not written yet");
    }
};

acyka::client client{std::make_shared<acyka::bearer_token>(token), std::make_shared<my_transport>()};
```

## Names

The schema writes `shikimoriId` and this library `shikimori_id`. What a question needs is an argument, and what it can be given besides is a struct filled in by name.

## Licence

MIT.
