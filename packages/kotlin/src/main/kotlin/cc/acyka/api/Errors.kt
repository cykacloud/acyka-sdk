package cc.acyka.api

import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

/**
 * One type to a refusal, out of the closed list the server keeps.
 *
 * Every refusal is a sentence somebody can read and a word a program can switch on:
 * `This token cannot read lists.` and `MISSING_SCOPE`. Catch the class you can do
 * something about; show or log the [message]; follow [docs] when neither is enough.
 */
public sealed class AcykaException(
    /** the sentence, in English */
    override val message: String,
    /** the HTTP status that goes with it, 0 when nothing answered */
    public val status: Int,
    /** what came beside the sentence: the scope, the field, the seconds */
    public val detail: JsonObject,
    /** the method that was refused, for a log that has to be read six months later */
    public val operation: String,
    cause: Throwable? = null,
) : Exception(message, cause) {

    /**
     * The word: `NOT_FOUND`, `MISSING_SCOPE`, `RATE_LIMITED`… Empty when whatever
     * answered was not the API.
     */
    public val code: String = detail.text("code").orEmpty()

    /** The page on acyka.dev that explains this refusal. */
    public val docs: String? get() = field("docs")

    /** A named string out of [detail], where there is one. */
    public fun field(name: String): String? = detail.text(name)

    /** Whether asking again could plausibly answer differently. */
    public open val retryable: Boolean get() = false

    override fun toString(): String =
        "${javaClass.name}: $message (${code.ifEmpty { status.toString() }}, asking for $operation)"
}

/** No token, one that has expired, or one whose application was switched off. */
public class Unauthenticated internal constructor(message: String, detail: JsonObject, operation: String) :
    AcykaException(message, 401, detail, operation)

/** The person may not do this, or keeps what was asked for to themselves. */
public open class NotAllowed internal constructor(message: String, detail: JsonObject, operation: String) :
    AcykaException(message, 403, detail, operation)

/**
 * The token is good and does not carry what this needs.
 *
 * **Refreshing will not help**: the new token carries the same permissions. Ask the
 * person again, with [scope] added.
 */
public class MissingScope internal constructor(message: String, detail: JsonObject, operation: String) :
    NotAllowed(message, detail, operation) {
    /** The permission that was missing. */
    public val scope: String? get() = field("scope")
}

/** There is nothing there, or there is and it is not for whoever is asking. */
public class NotFound internal constructor(message: String, detail: JsonObject, operation: String) :
    AcykaException(message, 404, detail, operation)

/**
 * The question is wrong or costs too much, or one of its values is wrong:
 * `field("field")` says which, where it is one.
 */
public class Invalid internal constructor(message: String, status: Int, detail: JsonObject, operation: String) :
    AcykaException(message, status, detail, operation)

/**
 * The minute is spent.
 *
 * The client waits by itself, so this arrives only when the retries have run out or
 * the wait is longer than [Options.maxWaitMillis].
 */
public class RateLimited internal constructor(
    message: String,
    detail: JsonObject,
    operation: String,
    /** seconds until it is worth asking again */
    public val retryAfter: Long,
) : AcykaException(message, 429, detail, operation) {
    override val retryable: Boolean get() = true
}

/** Something broke on our side, or in front of it. */
public class ServerError internal constructor(message: String, status: Int, detail: JsonObject, operation: String) :
    AcykaException(message, status, detail, operation) {
    override val retryable: Boolean get() = true
}

/** A status this client has no name for, which is a server that has grown one. */
public class Unexpected internal constructor(message: String, status: Int, detail: JsonObject, operation: String) :
    AcykaException(message, status, detail, operation)

/** Nothing answered: a socket, a timeout, a proxy. */
public class Unreachable internal constructor(operation: String, cause: Throwable) :
    AcykaException("The API did not answer.", 0, word("UNREACHABLE"), operation, cause) {
    override val retryable: Boolean get() = true
}

/**
 * The answer arrived and was not the shape the schema says.
 *
 * Its own type rather than folded into [Unreachable], because the two mean
 * opposite things about what to do next: a socket is worth retrying and a shape
 * that does not parse never will be.
 */
public class Malformed internal constructor(operation: String, cause: Throwable) :
    AcykaException("The API answered something this client could not read.", 0, word("MALFORMED"), operation, cause)

/** The door that hands out tokens refused, as RFC 6749 names it. */
public class OauthException(
    public val error: String,
    public val description: String?,
) : Exception(listOfNotNull(error, description).joinToString(": "))

/** What the server said about the caller's minute. */
public data class Pace(
    val limit: Long? = null,
    val remaining: Long? = null,
    /** seconds until the window turns */
    val reset: Long? = null,
    /** what the question cost */
    val cost: Long? = null,
)

private fun word(code: String): JsonObject = buildJsonObject { put("code", code) }

/** What a word stands for, and the answer's own status when there is no word. */
internal fun statusOf(detail: JsonObject, http: Int): Int = when (detail.text("code")) {
    "UNAUTHENTICATED" -> 401
    "MISSING_SCOPE", "NOT_ALLOWED" -> 403
    "NOT_FOUND" -> 404
    "INVALID", "BAD_QUERY", "TOO_EXPENSIVE" -> 400
    "RATE_LIMITED" -> 429
    "INTERNAL" -> 500
    else -> if (http >= 400) http else 502
}

internal fun refusal(
    status: Int,
    message: String,
    detail: JsonObject,
    operation: String,
    retryAfter: Long,
): AcykaException = when {
    status == 400 || status == 422 -> Invalid(message, status, detail, operation)
    status == 401 -> Unauthenticated(message, detail, operation)
    status == 403 && detail.text("code") == "MISSING_SCOPE" -> MissingScope(message, detail, operation)
    status == 403 -> NotAllowed(message, detail, operation)
    status == 404 -> NotFound(message, detail, operation)
    status == 429 -> RateLimited(message, detail, operation, retryAfter)
    status >= 500 -> ServerError(message, status, detail, operation)
    else -> Unexpected(message, status, detail, operation)
}
