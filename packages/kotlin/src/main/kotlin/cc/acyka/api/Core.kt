package cc.acyka.api

import io.ktor.client.HttpClient
import io.ktor.client.plugins.HttpTimeout
import io.ktor.client.plugins.contentnegotiation.ContentNegotiation
import io.ktor.client.request.header
import io.ktor.client.request.post
import io.ktor.client.request.setBody
import io.ktor.client.statement.HttpResponse
import io.ktor.client.statement.bodyAsText
import io.ktor.http.ContentType
import io.ktor.http.HttpHeaders
import io.ktor.http.contentType
import io.ktor.serialization.kotlinx.json.json
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.delay
import kotlinx.serialization.json.Json as KotlinJson
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.decodeFromJsonElement
import kotlinx.serialization.json.encodeToJsonElement
import kotlinx.serialization.json.longOrNull
import kotlinx.serialization.json.put

/**
 * How this client reads and writes JSON.
 *
 * `ignoreUnknownKeys`, because a field the server adds must not break a client that
 * was built before it. `explicitNulls = false`, because what was not given to the
 * door that hands out tokens must not be sent to it as a null.
 */
public val Json: KotlinJson = KotlinJson {
    ignoreUnknownKeys = true
    explicitNulls = false
    encodeDefaults = false
}

/** One of the documents this client sends, and how to read its answer. */
@PublishedApi
internal class Question(
    /** the operation's name, which is what an exception says was asked */
    val name: String,
    val text: String,
    /** the way down from `data` to the answer */
    val at: List<String> = emptyList(),
    /** no answer is an answer: a null is handed over rather than thrown */
    val maybe: Boolean = false,
    /** it changes something, so it is not sent again unless it was turned away */
    val change: Boolean = false,
)

/** What a question is asked with. */
@PublishedApi
internal class Variables {
    @PublishedApi
    internal val given: MutableMap<String, JsonElement> = mutableMapOf()

    /**
     * What is null was not given and is left out: the server then uses its own
     * default. `0` and `false` are answers and are sent.
     */
    inline fun <reified T : Any> give(name: String, value: T?) {
        if (value != null) given[name] = Json.encodeToJsonElement(value)
    }

    /** The same, for what has a null that means something. */
    inline fun <reified T : Any> write(name: String, value: T?) {
        given[name] = if (value == null) JsonNull else Json.encodeToJsonElement(value)
    }
}

public data class Options(
    /** where to ask; nobody but us needs to change this */
    val url: String = "https://public-api.acyka.dev/graphql",
    val timeoutMillis: Long = 30_000,
    /** how many times a retryable answer is retried; 0 turns it off entirely */
    val retries: Int = 3,
    /**
     * The longest this will ever sleep on a 429 before giving up, in millis.
     *
     * Without a ceiling, a client that has spent its minute and asked for a
     * hundred pages suspends for the whole window inside one call — which looks
     * exactly like a hang to whoever is waiting on it.
     */
    val maxWaitMillis: Long = 65_000,
    /** told after every answer, so a caller can watch its own budget */
    val onPace: ((Pace) -> Unit)? = null,
    val userAgent: String = "acyka-kotlin/1",
)

/**
 * One question, and everything that happens around it.
 *
 * The generated methods are thin on purpose — they name a document and its
 * variables, and hand all of the interesting decisions here:
 *
 * - **waiting exactly as long as the server asked.** Every answer carries
 *   `X-RateLimit-Remaining` and `X-RateLimit-Reset`, and a 429 carries
 *   `Retry-After`.
 * - **retrying only what is safe to retry.** A 429, and for a read a 5xx or a
 *   socket that never answered. A change is not sent twice when nobody can say
 *   whether the first one happened: that is how a post gets written twice.
 * - **refreshing once on a 401.**
 * - **taking the answer out of its wrapping.** A caller asked for an anime's
 *   characters, not for `data.anime.characters`.
 * - **turning a refusal into the right exception**, by the word it carries, or by
 *   the status when whatever answered was not the API.
 */
public class Core internal constructor(
    private val auth: Auth,
    private val options: Options,
    private val http: HttpClient,
) {
    /** What the last answer said about this client's minute. */
    @Volatile
    public var pace: Pace = Pace()
        private set

    internal suspend inline fun <reified T> ask(question: Question, with: Variables.() -> Unit = {}): T {
        val answer = answer(question, Variables().apply(with))
        return try {
            Json.decodeFromJsonElement<T>(answer)
        } catch (cause: Throwable) {
            throw Malformed(question.name, cause)
        }
    }

    internal suspend fun answer(question: Question, variables: Variables): JsonElement {
        val body = buildJsonObject {
            put("query", question.text)
            put("variables", JsonObject(variables.given))
        }.toString()
        // a change that may have happened already may not happen twice
        val again = !question.change
        var refreshed = false
        var attempt = 0

        while (true) {
            val response: HttpResponse = try {
                http.post(options.url) {
                    header(HttpHeaders.Accept, "application/json")
                    header(HttpHeaders.UserAgent, options.userAgent)
                    auth.fresh().takeIf { it.isNotEmpty() }?.let { header(HttpHeaders.Authorization, "Bearer $it") }
                    contentType(ContentType.Application.Json)
                    setBody(body)
                }
            } catch (cause: Throwable) {
                if (cause is AcykaException || cause is OauthException || cause is CancellationException) throw cause
                // Nothing answered. Worth one more go for the same reason a 5xx
                // is — a dropped socket during a deploy is a gap, not a refusal.
                if (again && attempt < options.retries) {
                    delay(backoff(attempt))
                    attempt += 1
                    continue
                }
                throw Unreachable(question.name, cause)
            }

            val seen = Pace(
                limit = response.headers["x-ratelimit-limit"]?.toLongOrNull(),
                remaining = response.headers["x-ratelimit-remaining"]?.toLongOrNull(),
                reset = response.headers["x-ratelimit-reset"]?.toLongOrNull(),
                cost = response.headers["x-query-cost"]?.toLongOrNull(),
            )
            pace = seen
            options.onPace?.invoke(seen)

            // A proxy's own 502 is html, and a parse error there would tell the
            // caller nothing about what happened.
            val said = response.bodyAsText()
            val answered = runCatching { Json.parseToJsonElement(said) as? JsonObject }.getOrNull()
            val wrong = answered?.let(::wrong)
            val overTheWire = response.status.value
            if (overTheWire in 200..299 && wrong == null && answered != null) {
                return unwrap(question, answered["data"] ?: JsonNull)
            }

            val refused = wrong ?: Refusal("", JsonObject(emptyMap()))
            val message = refused.message.ifEmpty { "The API answered with HTTP $overTheWire." }
            val detail = refused.detail
            val status = statusOf(detail, overTheWire)

            if (status == 401 && !refreshed) {
                refreshed = true
                auth.forget()
                // A second 401 after this is the server saying the credential is
                // wrong rather than stale, and refreshing again would produce
                // the same one.
                val fresh = runCatching { auth.fresh() }.getOrDefault("")
                if (fresh.isNotEmpty()) continue
                throw Unauthenticated(message, detail, question.name)
            }

            val asked = response.headers[HttpHeaders.RetryAfter]?.toLongOrNull()
                ?: detail.number("retryAfter")
                ?: seen.reset
                ?: 0
            if ((status == 429 || (again && status >= 500)) && attempt < options.retries) {
                // The server's own number rather than a guess: too little and it
                // is refused again, too much and the client sleeps for nothing.
                val wait = if (status == 429) maxOf(asked, 1L) * 1000 else backoff(attempt)
                if (wait <= options.maxWaitMillis) {
                    delay(wait)
                    attempt += 1
                    continue
                }
            }

            throw refusal(status, message, detail, question.name, asked)
        }
    }

    /** What a body says went wrong, or nothing if nothing did. */
    private fun wrong(body: JsonObject): Refusal? {
        val first = (body["errors"] as? JsonArray)?.firstOrNull() as? JsonObject ?: return null
        return Refusal(first.text("message").orEmpty(), first["extensions"] as? JsonObject ?: JsonObject(emptyMap()))
    }

    /** The answer, out of the wrapping it came in. */
    private fun unwrap(question: Question, data: JsonElement): JsonElement {
        var here = data
        question.at.forEachIndexed { depth, step ->
            here = (here as? JsonObject)?.get(step) ?: JsonNull
            if (here !is JsonNull) return@forEachIndexed
            if (question.maybe) return JsonNull
            if (depth == 0) {
                val said = "There is nothing by that name, or it is not for you to see."
                throw NotFound(said, buildJsonObject { put("code", "NOT_FOUND") }, question.name)
            }
            // further in: something that is there and is not shown to whoever is asking
            val detail = buildJsonObject {
                put("code", "NOT_ALLOWED")
                put("field", question.at.take(depth + 1).joinToString("."))
            }
            throw NotAllowed("They keep this to themselves.", detail, question.name)
        }
        return here
    }

    private class Refusal(val message: String, val detail: JsonObject)

    private fun JsonObject.number(name: String): Long? = (this[name] as? JsonPrimitive)?.longOrNull

    private fun backoff(attempt: Int): Long = minOf(250L shl minOf(attempt, 4), 4000L)

    internal companion object {
        fun http(options: Options): HttpClient = HttpClient {
            expectSuccess = false
            install(ContentNegotiation) { json(Json) }
            install(HttpTimeout) {
                requestTimeoutMillis = options.timeoutMillis
            }
        }
    }
}

internal fun JsonObject.text(name: String): String? = (this[name] as? JsonPrimitive)?.contentOrNull
