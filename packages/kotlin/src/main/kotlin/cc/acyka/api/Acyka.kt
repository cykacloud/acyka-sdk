package cc.acyka.api

import io.ktor.client.HttpClient
import kotlinx.serialization.json.JsonObject

/**
 * The [Acyka](https://acyka.cc) API for Kotlin: the anime catalogue, public profiles,
 * and the lists and posts of whoever signed in to your application.
 *
 * ```kotlin
 * // your application by itself: the catalogue and public profiles
 * val acyka = Acyka(clientId, clientSecret)
 * val anime = acyka.anime(shikimoriId = 52991)
 *
 * acyka.catalogAll(genres = listOf("Drama"), minScore = 8.0)
 *     .collect { println(it.name) }
 *
 * // a person who signed in, with a token that renews itself
 * val theirs = Acyka(clientId, tokens, clientSecret, keep = { save(it) })
 * theirs.setStatus(animeId = anime.id, status = "WATCHING")
 * ```
 *
 * The methods are generated from the public schema and called what it calls them;
 * [ask] sends a question of your own. The rest is written by hand: the token that
 * renews itself, the waiting the server asks for, the walk through the pages, one
 * exception to a refusal, and the check of a webhook.
 *
 * Documentation: <https://acyka.dev>
 *
 * This constructor takes a way to hold a token of your own; the others make one.
 */
public class Acyka @JvmOverloads constructor(
    public val auth: Auth,
    options: Options = Options(),
    http: HttpClient = Core.http(options),
) : Methods(Core(auth, options, http)) {

    /**
     * Nobody in particular: the catalogue and public profiles with no application and
     * no token, 60 questions a minute from one address.
     */
    @JvmOverloads
    public constructor(options: Options = Options()) : this(Anonymous(), options)

    /**
     * Your application by itself, for a bot, a script, anything with no person in it.
     *
     * It can hold `catalog:read` and `people:read`, and asks for both unless [scopes]
     * says otherwise; the rest is about somebody.
     */
    @JvmOverloads
    public constructor(
        clientId: String,
        clientSecret: String,
        scopes: List<String> = emptyList(),
        options: Options = Options(),
        endpoints: Endpoints = Endpoints(),
    ) : this(AppOnly(clientId, clientSecret, scopes, endpoints), options)

    /**
     * A person who signed in. The token is renewed when it runs out, and [keep] is
     * told: **store what it is handed**, because the refresh token changes each time
     * and an old one signs the person out.
     */
    @JvmOverloads
    public constructor(
        clientId: String,
        tokens: Tokens,
        clientSecret: String? = null,
        keep: Keeper? = null,
        options: Options = Options(),
        endpoints: Endpoints = Endpoints(),
    ) : this(UserToken(clientId, tokens, clientSecret, keep, endpoints), options)

    /** A token you got some other way. When it runs out, it has run out. */
    @JvmOverloads
    public constructor(token: String, options: Options = Options()) : this(BearerToken(token), options)

    /** What the last answer said about this client's minute. */
    public val pace: Pace get() = core.pace

    /**
     * A question of your own: any GraphQL the schema allows, answered with its whole
     * `data`. An answer with an error in it is thrown, not returned.
     */
    @JvmOverloads
    public suspend fun ask(text: String, variables: JsonObject = JsonObject(emptyMap())): JsonObject {
        // anything that mentions a mutation is taken for one, and not sent twice
        val question = Question(name = "ask", text = text, change = "mutation" in text)
        return core.ask(question) { given.putAll(variables) }
    }
}
