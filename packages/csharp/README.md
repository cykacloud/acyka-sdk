<!-- Generated: the words are the same for all six, and the code is out of samples/. -->

# Acyka for .NET

The [Acyka](https://acyka.cc) API for C#: the anime catalogue, public profiles, and the lists and posts of whoever signed in to your application.

**[acyka.dev](https://acyka.dev)** has the guides, the reference and a sandbox.

```bash
dotnet add package Acyka
```

.NET 8 or newer. No dependencies.

## Start

The catalogue and public profiles answer with no keys at all, 60 times a minute from one address:

```csharp
using Acyka;

var acyka = new AcykaClient();
var anime = await acyka.AnimeAsync(shikimoriId: 52991);
Console.WriteLine($"{anime.Name} {anime.Episodes}");
```

For an application of your own, make one at [console.acyka.dev](https://console.acyka.dev) and take its id and secret. Its minute is counted apart from everybody else's, and is 300.

```csharp
using Acyka;

var acyka = new AcykaClient(
    Environment.GetEnvironmentVariable("ACYKA_ID")!,
    Environment.GetEnvironmentVariable("ACYKA_SECRET")!);

var anime = await acyka.AnimeAsync(shikimoriId: 52991);
Console.WriteLine($"{anime.Name} {anime.Year} {anime.Score.Value}");
```

This is your application by itself. It can read the catalogue and public profiles (`catalog:read`, `people:read`); everything else is about a person, and needs one to sign in. The token is asked for when it is first needed and again when it runs out.

## A list to its end

```csharp
await foreach (var anime in acyka.CatalogAllAsync(genres: ["Drama"], minScore: 8))
{
    Console.WriteLine(anime.Name);
}

// or a page by hand: `Next` goes back as `after`
var page = await acyka.CatalogAsync(genres: ["Drama"], first: 20);
if (page.Next is not null)
{
    page = await acyka.CatalogAsync(genres: ["Drama"], first: 20, after: page.Next);
}
```

## Somebody signs in

```csharp
const string redirectUri = "https://example.com/callback";

// 1. before you send them: keep `pair.Verifier` and `asked.State` in the session
var pair = Flows.Pkce();
var asked = Flows.AuthorizeUrl(
    clientId,
    redirectUri,
    ["profile", "lists:read", "lists:write", "offline_access"],
    pair.Challenge);

// 2. when they come back, and `state` is the one you kept
var tokens = await Flows.ExchangeCodeAsync(clientId, code, redirectUri, pair.Verifier, clientSecret);
```

`offline_access` is what lets you act when they are not there. Without it the sign-in lasts an hour.

## Act for them

```csharp
var theirs = new AcykaClient(clientId, tokens, clientSecret, keep: Save);

var me = await theirs.ViewerAsync();
var anime = await theirs.AnimeAsync(shikimoriId: 52991);

await theirs.SetStatusAsync(anime.Id, "WATCHING");
await theirs.SetProgressAsync(anime.Id, episode: 4);
await theirs.RateAsync(anime.Id, score: 9);
```

**Keep what you are handed.** The refresh token changes every time the access token is renewed, and using an old one signs the person out. Requests that notice the same expiry together renew it once.

## Something with no browser

A television or a terminal shows a code, and the person types it on their phone.

```csharp
var started = await Flows.StartDeviceAsync(clientId, ["profile", "lists:read"]);
Console.WriteLine($"open {started.VerificationUri} and type {started.UserCode}");

var tokens = await Flows.AwaitDeviceAsync(clientId, started.DeviceCode, started.Interval);
var theirs = new AcykaClient(clientId, tokens);
```

## When it says no

```csharp
try
{
    await theirs.ListAsync("abc");
}
catch (NotFoundException)
{
    Console.WriteLine("no such list, or it is not theirs to see");
}
catch (MissingScopeException refused)
{
    Console.WriteLine($"ask them again, with {refused.Scope}");
}
catch (AcykaException refused)
{
    Console.WriteLine($"{refused.Code} {refused.Message} {refused.Docs}");
}
```

Each refusal is a type of its own: `Code` is a word to switch on, `Message` a sentence to read, `Docs` the page about it.

## Its own pace

Every answer says how much of the minute is left. The client reads it: after a 429 it waits exactly as long as it was asked to and tries again. A 5xx or a dropped connection is retried for a question and never for a change, because the change may have happened. A wait longer than the limit is a `RateLimitedException`.

```csharp
var acyka = new AcykaClient(clientId, clientSecret, options: new Options
{
    Retries = 3, // 0 turns it off
    MaxWait = TimeSpan.FromSeconds(65), // a longer wait is a RateLimitedException instead
    OnPace = pace => gauge(pace.Remaining),
});
```

## Webhooks

Add an address to your application in the console, and hear about things instead of asking.

```csharp
using Acyka;

/// <param name="body">The bytes as they came, before any parsing.</param>
/// <param name="signature">The <c>X-Acyka-Signature</c> header.</param>
public static int Receive(byte[] body, string? signature)
{
    Webhooks.Delivery delivery;
    try
    {
        var secret = Environment.GetEnvironmentVariable("ACYKA_WEBHOOK_SECRET")!;
        delivery = Webhooks.Verify(body, signature, secret);
    }
    catch (BadSignatureException)
    {
        return 400;
    }
    if (delivery.Data is EpisodeAired aired)
    {
        Console.WriteLine($"episode {aired.Episode} of {aired.ShikimoriId}");
    }
    return 204;
}
```

It signs over the raw bytes, compares in constant time, and turns away a delivery older than five minutes, so one that was overheard cannot be sent again.

## A question of your own

The API is GraphQL, and the methods are the questions people ask most. `ask` sends any other that [the schema](https://acyka.dev/en/api) allows.

```csharp
var data = await acyka.AskAsync(
    "query Watch($id: Int!) { anime(shikimoriId: $id) { name(lang: EN) episodes } }",
    new Dictionary<string, object?> { ["id"] = 52991 });
Console.WriteLine(data.GetProperty("anime").GetProperty("name"));
```

## Names

The schema writes `shikimoriId` and a record `ShikimoriId`, as C# does.

## Licence

MIT.
