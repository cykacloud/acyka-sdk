# Sign in with Acyka on Android

One call that opens the [Acyka](https://acyka.cc) app, where the person says yes, and returns a code. Without the app on the phone, or with an old one, the same question opens in a browser tab. Your code does not see the difference.

**[acyka.dev/en/native/android](https://acyka.dev/en/native/android)** is the guide: the card in the console, the code, and where a token is kept.

```kotlin
android {
    defaultConfig {
        // your App URL from the console, without https://
        manifestPlaceholders["acykaLoginHost"] = "app100001.login.acyka.dev"
    }
}

dependencies {
    implementation("cc.acyka:login-android:1.2.1")
}
```

Until it is in Maven Central it comes from `maven("https://acyka.dev/packages/maven")`. Android 6 or newer.

## What is here

| | |
|---|---|
| `login` | The library: `AcykaLogin`, an activity result contract, and `exchange()` for the code |
| `example` | An app with one button, and the code acyka.dev shows |

```bash
./gradlew :login:testDebugUnitTest
./gradlew :example:installDebug -Pacyka.clientId=acy_… -Pacyka.loginHost=app….login.acyka.dev
```

The example needs a card of its own: the package `cc.acyka.example` and the fingerprint of your debug key.

## What it is careful about

- It opens an app only if that app is signed by Acyka, and not because of its package name.
- The answer comes back as an activity result, so no other app can catch it on the way. From a browser it comes back through a verified App Link.
- PKCE and `state` are made for every question and checked before you get the code. There is no place for a client secret, because an app cannot keep one.

## Licence

MIT.
