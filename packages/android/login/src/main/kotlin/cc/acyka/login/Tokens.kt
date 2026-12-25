package cc.acyka.login

import androidx.annotation.WorkerThread
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL
import java.net.URLEncoder
import org.json.JSONObject

/**
 * What a code turns into.
 *
 * [accessToken] goes with every question to the API and lives an hour.
 * [refreshToken] is here only if `offline_access` was asked for, and it changes
 * each time it is used: keep the new one, the old one is dead.
 */
public data class AcykaTokens(
    val accessToken: String,
    val expiresIn: Long,
    val scopes: List<String>,
    val refreshToken: String?,
    val idToken: String?,
) {
    // a token in a log is a token given away
    override fun toString(): String = "AcykaTokens(scopes=$scopes, expiresIn=$expiresIn)"

    internal companion object {
        fun read(body: String): AcykaTokens {
            val json = JSONObject(body)
            fun text(name: String): String? = if (json.isNull(name)) null else json.getString(name)
            return AcykaTokens(
                accessToken = json.getString("access_token"),
                expiresIn = json.optLong("expires_in", 3600),
                scopes = text("scope").orEmpty().split(' ').filter { it.isNotEmpty() },
                refreshToken = text("refresh_token"),
                idToken = text("id_token"),
            )
        }
    }
}

/** The server would not take the code: [error] is OAuth's own word, usually `invalid_grant`. */
public class AcykaLoginException(public val error: String, description: String?) :
    IOException(if (description == null) error else "$error: $description")

/**
 * Spend the code. Blocks, so call it off the main thread:
 * `withContext(Dispatchers.IO) { answer.exchange() }`.
 *
 * A code works once and lives for a minute, so there is no second try with the
 * same one: after a failure the person signs in again.
 */
@WorkerThread
@Throws(IOException::class)
public fun AcykaAnswer.Code.exchange(): AcykaTokens {
    val form = listOf(
        "grant_type" to "authorization_code",
        "client_id" to clientId,
        "code" to code,
        "redirect_uri" to redirectUri,
        "code_verifier" to verifier,
    ).joinToString("&") { (name, value) -> "$name=${URLEncoder.encode(value, "UTF-8")}" }

    val connection = URL("https://external.moe/oauth2/token").openConnection() as HttpURLConnection
    try {
        connection.requestMethod = "POST"
        connection.connectTimeout = 15_000
        connection.readTimeout = 15_000
        connection.doOutput = true
        connection.setRequestProperty("Content-Type", "application/x-www-form-urlencoded")
        connection.setRequestProperty("Accept", "application/json")
        connection.outputStream.use { it.write(form.toByteArray()) }
        if (connection.responseCode == 200) {
            return AcykaTokens.read(connection.inputStream.bufferedReader().use { it.readText() })
        }
        val said = connection.errorStream?.bufferedReader()?.use { it.readText() }.orEmpty()
        val refusal = runCatching { JSONObject(said) }.getOrNull()
        throw AcykaLoginException(
            refusal?.optString("error")?.takeIf { it.isNotEmpty() } ?: "HTTP ${connection.responseCode}",
            refusal?.optString("error_description")?.takeIf { it.isNotEmpty() },
        )
    } finally {
        connection.disconnect()
    }
}
