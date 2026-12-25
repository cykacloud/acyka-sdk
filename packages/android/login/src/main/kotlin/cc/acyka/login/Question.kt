package cc.acyka.login

import java.net.URI
import java.net.URLDecoder
import java.net.URLEncoder
import java.security.MessageDigest
import java.security.SecureRandom

/**
 * One question, and what proves the answer is to it.
 *
 * No Android in here, so the part that decides whether an answer is ours is
 * tested without a phone.
 */
internal data class Question(
    val clientId: String,
    val redirectUri: String,
    val scopes: String,
    val nonce: String?,
    val verifier: String = random(32),
    val state: String = random(18),
) {
    /** The same address for the app and for the browser: whoever is there answers it. */
    val address: String
        get() = "$DOOR?" + listOfNotNull(
            "response_type" to "code",
            "client_id" to clientId,
            "redirect_uri" to redirectUri,
            "scope" to scopes,
            "state" to state,
            "code_challenge" to challenge(verifier),
            "code_challenge_method" to "S256",
            nonce?.let { "nonce" to it },
        ).joinToString("&") { (name, value) -> "$name=${URLEncoder.encode(value, "UTF-8")}" }

    fun read(answer: String): AcykaAnswer {
        val uri = runCatching { URI(answer) }.getOrNull()
        if (uri == null || "${uri.scheme}://${uri.rawAuthority}${uri.rawPath}" != redirectUri) {
            return failed("state_mismatch", "The answer came to an address nobody asked it to come to.")
        }
        val said = uri.rawQuery.orEmpty().split('&').filter { it.isNotEmpty() }.associate {
            URLDecoder.decode(it.substringBefore('='), "UTF-8") to URLDecoder.decode(it.substringAfter('=', ""), "UTF-8")
        }
        // An answer to somebody else's question, or to one of ours from before.
        // Spending its code would sign this person in as whoever began it.
        if (said["state"] != state) return failed("state_mismatch", "The answer is not to the question that was asked.")
        val code = said["code"]
        return when {
            !code.isNullOrEmpty() -> AcykaAnswer.Code(code, verifier, clientId, redirectUri)
            said["error"] == "access_denied" -> AcykaAnswer.Cancelled
            else -> failed(said["error"] ?: "server_error", said["error_description"] ?: "Acyka answered with neither a code nor an error.")
        }
    }

    companion object {
        const val DOOR = "https://acyka.cc/oauth/app"

        /** What the Acyka app says when it will not even draw the screen, in names of this library's own. */
        fun refused(key: String): AcykaAnswer = when (key) {
            "errors.oauthCallerUnknown" -> failed("caller_unknown", "This package and the certificate it is signed with are not among the application's native apps in the console.")
            "errors.oauthRedirectUnknown" -> failed("redirect_unknown", "acykaLoginHost is not this application's App URL.")
            "errors.oauthAppNotFound" -> failed("app_not_found", "There is no application with this client id.")
            "errors.oauthClientDisabled" -> failed("app_disabled", "This application has been switched off.")
            else -> failed("server_error", key)
        }

        fun failed(error: String, description: String) =
            AcykaAnswer.Failed(error, "$description https://acyka.dev/en/native/errors#${error.replace('_', '-')}")

        fun challenge(verifier: String): String = encode(MessageDigest.getInstance("SHA-256").digest(verifier.toByteArray()))

        private fun random(bytes: Int): String = encode(ByteArray(bytes).also { SecureRandom().nextBytes(it) })

        /** base64url without padding. `java.util.Base64` needs Android 8, and this runs on 6. */
        private fun encode(bytes: ByteArray): String {
            val letters = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_"
            return buildString {
                for (at in bytes.indices step 3) {
                    val left = bytes.size - at
                    val three = (bytes[at].toInt() and 255 shl 16) or
                        ((if (left > 1) bytes[at + 1].toInt() and 255 else 0) shl 8) or
                        (if (left > 2) bytes[at + 2].toInt() and 255 else 0)
                    append(letters[three shr 18])
                    append(letters[three shr 12 and 63])
                    if (left > 1) append(letters[three shr 6 and 63])
                    if (left > 2) append(letters[three and 63])
                }
            }
        }
    }
}
