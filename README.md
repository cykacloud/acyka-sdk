<div align="center">

<img src="assets/banner.svg" width="100%" alt="Acyka sdk: the public API, in six languages" />

**The Acyka API in six languages, generated from one schema.**

[**acyka.dev**](https://acyka.dev) · [console](https://console.acyka.dev) · [reference](https://acyka.dev/en/api) · [ready projects](https://acyka.dev/en/ready)

</div>

## The libraries

| Language | Needs | |
|---|---|---|
| **TypeScript** | Node 20, Bun, Deno, Workers or a browser | [packages/typescript](packages/typescript) |
| **Python** | 3.11 | [packages/python](packages/python) |
| **Rust** | 1.75 | [packages/rust](packages/rust) |
| **Kotlin** | JVM 17, or Android | [packages/kotlin](packages/kotlin) |
| **C#** | .NET 8 | [packages/csharp](packages/csharp) |
| **C++** | C++20, headers only | [packages/cpp](packages/cpp) |

Signing in through the installed Acyka app has two more:
[packages/android](packages/android) is a library for Android with an example that uses it,
and [examples/apple](examples/apple) is one Swift file with a project for iPhone, iPad and
Mac around it. [How it works](https://acyka.dev/en/native).

They are installed from `acyka.dev/packages`, where every release goes:

```bash
V=1.2.1   # one version for all of them, the newest tag of this repository

# TypeScript
echo '@acyka:registry=https://acyka.dev/packages/npm/' >> .npmrc
bun add @acyka/api

# Python
pip install https://acyka.dev/packages/pypi/acyka-$V-py3-none-any.whl

# C#
dotnet nuget add source https://acyka.dev/packages/nuget/index.json --name acyka
dotnet add package Acyka --version $V
```

Rust, Kotlin and C++ take a line or two of a build file, shown on
[acyka.dev](https://acyka.dev). None of the six is in its language's public registry
yet.

A language that is not here is any GraphQL client away. The API is one address, and a
`GET` answers with the whole schema and wants no token:

```bash
curl https://public-api.acyka.dev/graphql
```

## What is in here

```
schema.graphql      what can be asked, read off the live server
operations/         what the libraries ask of it, a file per part
webhooks.graphql    what a webhook delivers
samples/            the code the READMEs and acyka.dev show, a whole program each
contract.json       all of it read together
packages/           the six libraries, and signing in on Android
examples/           signing in from an app, on Apple and on a computer
```

**Generated:** the types, a method for each operation, the webhook events and the
libraries' READMEs. A file that is generated says so in its first line.

**Written by hand, once per language:** signing in (a person with PKCE, an application
by itself, a device with no browser), the token that renews itself, waiting for exactly
as long as the server says, going through every page, an error type per refusal, and
checking a webhook's signature.

What no method asks goes through `ask`, which takes a document of your own.

## Start from something ready

Small programs on top of these libraries, each to be taken as your own:
[a Telegram bot](https://github.com/cykacloud/acyka-telegram-starter),
[a Discord bot](https://github.com/cykacloud/acyka-discord-starter),
[a page with no server](https://github.com/cykacloud/acyka-web-starter),
[a command line](https://github.com/cykacloud/acyka-terminal),
[a card for a GitHub profile](https://github.com/cykacloud/acyka-card), and signing in
[on iPhone and Mac](https://github.com/cykacloud/acyka-apple-login) and
[on Android](https://github.com/cykacloud/acyka-android-login).
[What they look like](https://acyka.dev/en/ready).

## Versions, and changing something

Every commit here is one release, and its tag is the version of all the libraries at
once. They are made from the same schema, so one number means the same API in every
language.

Something is wrong, or missing? [Open an issue](https://github.com/cykacloud/acyka-sdk/issues)
with the question you sent and the answer you got. A pull request is welcome too: it is
taken by hand, and comes out with the next release.

To build a library, go to its folder: each is an ordinary package of its language.

| Library | To check it |
|---|---|
| TypeScript | `bun install && bun run check && bun test` |
| Python | `python3 -m venv .venv && .venv/bin/pip install . pytest && .venv/bin/pytest` |
| Rust | `cargo test` |
| Kotlin | `./gradlew test` |
| Signing in on Android | `./gradlew :login:test`, with the Android SDK |
| C# | `dotnet test` |
| C++ | `cmake -B build && cmake --build build && ctest --test-dir build`, with libcurl |

## Licence

[MIT](LICENSE). Using the API needs an application, made at
[console.acyka.dev](https://console.acyka.dev).
