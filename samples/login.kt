package samples.login

// show
import cc.acyka.api.authorizeUrl
import cc.acyka.api.exchangeCode
import cc.acyka.api.pkce

// end
suspend fun login(clientId: String, clientSecret: String, code: String) {
    // show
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
    // end
    println("${asked.url} $tokens")
}
