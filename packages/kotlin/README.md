<!-- Generated: the words are the same for all six, and the code is out of samples/. -->

# acyka for Kotlin

The [Acyka](https://acyka.cc) API for Kotlin: the anime catalogue, public profiles, and the lists and posts of whoever signed in to your application.

**[acyka.dev](https://acyka.dev)** has the guides, the reference and a sandbox.

```kotlin
dependencies {
    implementation("cc.acyka:acyka:1.2.0")
}
```

JVM 17 or newer, and Android. Coroutines and ktor underneath.

## Start

The catalogue and public profiles answer with no keys at all, 60 times a minute from one address:

```kotlin
import cc.acyka.api.Acyka

suspend fun main() {
    val anime = Acyka().anime(shikimoriId = 52991)
    println("${anime.name} ${anime.episodes}")
}
```

For an application of your own, make one at [console.acyka.dev](https://console.acyka.dev) and take its id and secret. Its minute is counted apart from everybody else's, and is 300.

```kotlin
import cc.acyka.api.Acyka

suspend fun main() {
    val acyka = Acyka(System.getenv("ACYKA_ID"), System.getenv("ACYKA_SECRET"))

    val anime = acyka.anime(shikimoriId = 52991)
    println("${anime.name} ${anime.year} ${anime.score.value}")
}
```

This is your application by itself. It can read the catalogue and public profiles (`catalog:read`, `people:read`); everything else is about a person, and needs one to sign in. The token is asked for when it is first needed and again when it runs out.

## A list to its end

```kotlin
acyka.catalogAll(genres = listOf("Drama"), minScore = 8.0).collect { println(it.name) }

// or a page by hand: `next` goes back as `after`
val page = acyka.catalog(genres = listOf("Drama"), first = 20)
val more = page.next?.let { acyka.catalog(genres = listOf("Drama"), first = 20, after = it) }
```

## Somebody signs in

```kotlin
import cc.acyka.api.authorizeUrl
import cc.acyka.api.exchangeCode
import cc.acyka.api.pkce

val redirectUri = "https://example.com/callback"

// 1. before you send them: keep `pair.verifier` and `asked.state` in the session
val pair = pkce()
val asked = authorizeUrl(
    clientId = clientId,
    redirectUri = redirectUri,
    challenge = pair.challenge,
    scopes = listOf("profile", "lists:read", "lists:write", "offline_access"),
)

// 2. when they come back to it, and `state` is the one you kept
val tokens = exchangeCode(
    clientId = clientId,
    clientSecret = clientSecret,
    code = code,
    redirectUri = redirectUri,
    verifier = pair.verifier,
)
```

`offline_access` is what lets you act when they are not there. Without it the sign-in lasts an hour.

## Act for them

```kotlin
val theirs = Acyka(clientId, tokens, clientSecret, keep = { save(it) })

val me = theirs.viewer()
val anime = theirs.anime(shikimoriId = 52991)

theirs.setStatus(animeId = anime.id, status = "WATCHING")
theirs.setProgress(animeId = anime.id, episode = 4)
theirs.rate(animeId = anime.id, score = 9)
```

**Keep what you are handed.** The refresh token changes every time the access token is renewed, and using an old one signs the person out. Requests that notice the same expiry together renew it once.

## Something with no browser

A television or a terminal shows a code, and the person types it on their phone.

```kotlin
import cc.acyka.api.Acyka
import cc.acyka.api.awaitDevice
import cc.acyka.api.startDevice

val started = startDevice(clientId, scopes = listOf("profile", "lists:read"))
println("open ${started.verificationUri} and type ${started.userCode}")

val tokens = awaitDevice(clientId, started.deviceCode, started.interval)
val theirs = Acyka(clientId, tokens)
```

## When it says no

```kotlin
import cc.acyka.api.AcykaException
import cc.acyka.api.MissingScope
import cc.acyka.api.NotFound

try {
    theirs.list(code = "abc")
} catch (refused: NotFound) {
    println("no such list, or it is not theirs to see")
} catch (refused: MissingScope) {
    println("ask them again, with ${refused.scope}")
} catch (refused: AcykaException) {
    println("${refused.code} ${refused.message} ${refused.docs}")
}
```

Each refusal is a type of its own: `code` is a word to switch on, `message` a sentence to read, `docs` the page about it.

## Its own pace

Every answer says how much of the minute is left. The client reads it: after a 429 it waits exactly as long as it was asked to and tries again. A 5xx or a dropped connection is retried for a question and never for a change, because the change may have happened. A wait longer than the limit is a `RateLimited`.

```kotlin
val options = Options(
    retries = 3, // 0 turns it off
    maxWaitMillis = 65_000, // a longer wait is a RateLimited instead
    onPace = { gauge(it.remaining) },
)
val acyka = Acyka(clientId, clientSecret, options = options)
```

## Webhooks

Add an address to your application in the console, and hear about things instead of asking.

```kotlin
import cc.acyka.api.EpisodeAired
import cc.acyka.api.Webhooks

/** [body] is the bytes as they came, before any parsing; [signature] is `X-Acyka-Signature`. */
fun receive(body: ByteArray, signature: String?): Int {
    val delivery = try {
        Webhooks.verify(body, signature, System.getenv("ACYKA_WEBHOOK_SECRET"))
    } catch (bad: Webhooks.BadSignature) {
        return 400
    }
    val data = delivery.data
    if (data is EpisodeAired) println("episode ${data.episode} of ${data.shikimoriId}")
    return 204
}
```

It signs over the raw bytes, compares in constant time, and turns away a delivery older than five minutes, so one that was overheard cannot be sent again.

## A question of your own

The API is GraphQL, and the methods are the questions people ask most. `ask` sends any other that [the schema](https://acyka.dev/en/api) allows.

```kotlin
val data = acyka.ask(
    "query Watch(\$id: Int!) { anime(shikimoriId: \$id) { name(lang: EN) episodes } }",
    buildJsonObject { put("id", 52991) },
)
```

## Licence

MIT.
