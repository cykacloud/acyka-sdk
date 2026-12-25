package samples.desktop

// show
import cc.acyka.api.Endpoints
import cc.acyka.api.authorizeUrl
import cc.acyka.api.pkce

// end
fun desktop(clientId: String, hasAcyka: Boolean) {
    // show
    // your program listens here, and the console has the same address, port and all
    val redirectUri = "http://127.0.0.1:8400/callback"

    val pair = pkce()
    val asked = authorizeUrl(
        clientId = clientId,
        redirectUri = redirectUri,
        challenge = pair.challenge,
        scopes = listOf("profile", "lists:read"),
        // the app where there is one, a browser where there is not
        endpoints = if (hasAcyka) Endpoints.Native else Endpoints(),
    )
    // end
    println(asked.url)
}
