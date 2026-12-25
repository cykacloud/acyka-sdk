package cc.acyka.api

import io.ktor.client.HttpClient
import io.ktor.client.engine.mock.MockEngine
import io.ktor.client.engine.mock.respond
import io.ktor.client.plugins.contentnegotiation.ContentNegotiation
import io.ktor.client.request.HttpRequestData
import io.ktor.http.HttpStatusCode
import io.ktor.http.content.TextContent
import io.ktor.http.headersOf
import io.ktor.serialization.kotlinx.json.json
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertIs
import kotlin.test.assertNull
import kotlin.test.assertTrue
import kotlinx.coroutines.flow.toList
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonObject

/**
 * The half of the client a document cannot generate, against a fake engine
 * rather than a mocked client: what is being tested is what happens to headers,
 * statuses and a body on the way through.
 */
class TransportTest {

    private val asked = mutableListOf<HttpRequestData>()

    /** A client that answers a scripted list and remembers what it was asked. */
    private fun client(
        answers: MutableList<Triple<Int, String, Map<String, String>>>,
        options: Options = Options(retries = 3),
        auth: Auth = BearerToken("acya_test"),
    ): Acyka {
        val engine = MockEngine { request ->
            asked += request
            val (status, body, headers) = answers.removeFirst()
            respond(
                content = body,
                status = HttpStatusCode.fromValue(status),
                headers = headersOf(
                    *(headers + ("Content-Type" to "application/json"))
                        .map { (k, v) -> k to listOf(v) }
                        .toTypedArray()
                ),
            )
        }
        val http = HttpClient(engine) {
            expectSuccess = false
            install(ContentNegotiation) { json(Json) }
        }
        return Acyka(auth, options, http)
    }

    private fun ok(data: String, headers: Map<String, String> = emptyMap()) =
        Triple(200, """{"data":$data}""", headers)

    /** What the API says when it will not, with the status it goes out under. */
    private fun no(status: Int, code: String, more: String = "", headers: Map<String, String> = emptyMap()) =
        Triple(
            status,
            """{"errors":[{"message":"A sentence.","extensions":{"code":"$code","docs":"https://acyka.dev/$code"$more}}]}""",
            headers,
        )

    private fun card(id: Int) =
        """{"id":"$id","shikimoriId":52991,"url":"https://acyka.cc/anime/52991","name":"Frieren",
            "originalName":null,"poster":null,"kind":"TV","status":"RELEASED","year":2023,"episodes":28,
            "adult":false,"score":{"value":9.1,"acyka":null,"votes":0,"outside":9.1}}"""

    private fun catalog(ids: List<Int>, next: String? = null) =
        """{"catalog":{"nodes":[${ids.joinToString(",", transform = ::card)}],"next":${next?.let { "\"$it\"" }}}}"""

    private fun sent(at: Int = 0): JsonObject =
        Json.parseToJsonElement((asked[at].body as TextContent).text).jsonObject

    @Test
    fun `with no keys it goes without a token, and a refusal is not asked about twice`() = runTest {
        val acyka = client(mutableListOf(ok("""{"genres":["Drama"]}"""), no(401, "UNAUTHENTICATED")), auth = Anonymous())
        assertEquals(listOf("Drama"), acyka.genres())
        assertNull(asked[0].headers["Authorization"])
        assertFailsWith<Unauthenticated> { acyka.viewer() }
        assertEquals(2, asked.size)
    }

    @Test
    fun `a question sends the token and parses the shape`() = runTest {
        val acyka = client(mutableListOf(ok(catalog(listOf(1)))))
        val found = acyka.catalog(text = "frieren")

        assertEquals("Frieren", found.nodes[0].name)
        assertEquals(9.1, found.nodes[0].score.value)
        // Null and zero are different answers, and a client must not collapse them.
        assertNull(found.nodes[0].score.acyka)
        assertNull(found.next)
        // and a page iterates, because that is what it looks like
        assertEquals(listOf("1"), found.map { it.id })

        assertEquals("Bearer acya_test", asked[0].headers["Authorization"])
        assertEquals("https://public-api.acyka.dev/graphql", asked[0].url.toString())
        assertEquals("POST", asked[0].method.value)
    }

    @Test
    fun `what was not given is not sent`() = runTest {
        val acyka = client(mutableListOf(ok(catalog(emptyList()))))
        acyka.catalog(yearFrom = 2020, genres = listOf("Drama"), first = 0)
        // `0` is an answer and is sent; `lang`, never given, is absent, and the
        // server uses its own default.
        assertEquals("""{"genres":["Drama"],"yearFrom":2020,"first":0}""", sent()["variables"].toString())
    }

    @Test
    fun `a null that means something is sent`() = runTest {
        val acyka = client(mutableListOf(ok("""{"rate":null}"""), ok("""{"setStatus":null}""")))
        assertFailsWith<NotFound> { acyka.rate(animeId = "a1", score = null) }
        assertFailsWith<NotFound> { acyka.setStatus(animeId = "a1", status = null) }
        assertEquals("""{"animeId":"a1","score":null}""", sent(0)["variables"].toString())
        assertEquals("""{"animeId":"a1","status":null}""", sent(1)["variables"].toString())
    }

    @Test
    fun `nothing is an answer only where it may be`() = runTest {
        val acyka = client(mutableListOf(ok("""{"viewer":{"anime":null}}""")))
        assertNull(acyka.viewerEntry(animeId = "a1"))
    }

    @Test
    fun `a refusal inside an answer is a refusal`() = runTest {
        suspend fun refused(answer: Triple<Int, String, Map<String, String>>): AcykaException {
            // twice, because a 401 is worth one more go
            val acyka = client(mutableListOf(answer, answer), Options(retries = 0))
            return assertFailsWith<AcykaException> { acyka.createPost(text = "hello") }
        }
        // over the wire it is a 200: the question was fine, the change was not
        fun why(code: String) = Triple(
            200,
            """{"data":{"createPost":null},"errors":[{"message":"Because.","path":["createPost"],
                "extensions":{"code":"$code","field":"text","retryAfter":12}}]}""",
            emptyMap<String, String>(),
        )

        assertIs<Unauthenticated>(refused(why("UNAUTHENTICATED")))
        assertIs<NotAllowed>(refused(why("NOT_ALLOWED")))
        assertIs<NotFound>(refused(why("NOT_FOUND")))
        val invalid = assertIs<Invalid>(refused(why("INVALID")))
        assertEquals(Triple("Because.", "INVALID", "text"), Triple(invalid.message, invalid.code, invalid.field("field")))
        assertEquals(12, assertIs<RateLimited>(refused(why("RATE_LIMITED"))).retryAfter)
        // Half of the answer is there, and handing it over as if it were all of it
        // would be a lie nobody can see.
        assertIs<ServerError>(
            refused(Triple(200, """{"data":{"createPost":null},"errors":[{"message":"away"}]}""", emptyMap()))
        )
    }

    @Test
    fun `something missing and something hidden are told apart`() = runTest {
        val acyka = client(mutableListOf(ok("""{"anime":null}"""), ok("""{"anime":{"characters":null}}""")))
        assertFailsWith<NotFound> { acyka.animeCharacters(id = "a1") }
        val hidden = assertFailsWith<NotAllowed> { acyka.animeCharacters(id = "a1") }
        assertEquals("anime.characters", hidden.field("field"))
    }

    @Test
    fun `a change is not sent twice after a 502`() = runTest {
        // It may have been written, and nobody here can tell.
        val acyka = client(mutableListOf(no(502, "INTERNAL")))
        assertFailsWith<ServerError> { acyka.createPost(text = "hello") }
        assertEquals(1, asked.size)
    }

    @Test
    fun `a list is walked to its end and not past it`() = runTest {
        val acyka = client(mutableListOf(ok(catalog(listOf(1, 2), next = "b")), ok(catalog(listOf(3, 4)))))
        val seen = acyka.catalogAll(first = 2).toList()
        assertEquals(listOf("1", "2", "3", "4"), seen.map { it.id })
        // A full last page is not a reason to ask again: the server said it is the last.
        assertEquals(listOf("""{"first":2}""", """{"first":2,"after":"b"}"""), listOf(0, 1).map { sent(it)["variables"].toString() })
    }

    @Test
    fun `a question of your own comes back whole`() = runTest {
        val acyka = client(mutableListOf(ok("""{"count":7}""")))
        assertEquals("""{"count":7}""", acyka.ask("{ count }").toString())
    }

    @Test
    fun `a refusal becomes the type that says what to do`() = runTest {
        val acyka = client(
            mutableListOf(no(403, "MISSING_SCOPE", ""","scope":"lists:read"""")),
            Options(retries = 0),
        )

        // whoever only cares that it was refused catches both
        val refused = assertIs<MissingScope>(assertFailsWith<NotAllowed> { acyka.viewerLists() })
        // a word to switch on, a sentence to read, a page to go to, and *which* scope,
        // which is the one thing they need in order to ask for it
        assertEquals("MISSING_SCOPE", refused.code)
        assertEquals("A sentence.", refused.message)
        assertEquals("https://acyka.dev/MISSING_SCOPE", refused.docs)
        assertEquals("lists:read", refused.scope)
        assertEquals("cc.acyka.api.MissingScope: A sentence. (MISSING_SCOPE, asking for viewerLists)", refused.toString())
        // and refreshing will not help, so it is not worth retrying
        assertTrue(!refused.retryable)
    }

    @Test
    fun `an answer that is not json still becomes the right type`() = runTest {
        // A proxy's own 502 is html, and a parse error there would tell the
        // caller nothing about what happened.
        val acyka = client(
            mutableListOf(Triple(502, "<html>502</html>", emptyMap())),
            Options(retries = 0),
        )
        val refused = assertFailsWith<ServerError> { acyka.genres() }
        assertEquals(502, refused.status)
        assertTrue(refused.retryable)
    }

    @Test
    fun `a 429 waits as long as retry-after said and then succeeds`() = runTest {
        val acyka = client(
            mutableListOf(
                no(429, "RATE_LIMITED", headers = mapOf("Retry-After" to "1")),
                ok("""{"genres":["Drama"]}"""),
            )
        )

        val genres = acyka.genres()

        assertEquals(listOf("Drama"), genres)
        // Two requests: the refusal, and the one after the wait. `runTest` runs
        // the virtual clock forward, so the delay is real to the code and free
        // to the suite.
        assertEquals(2, asked.size)
    }

    @Test
    fun `a wait past the ceiling is raised rather than slept through`() = runTest {
        // Suspending for a whole window inside one call looks exactly like a
        // hang to whoever is waiting on it.
        val acyka = client(
            mutableListOf(no(429, "RATE_LIMITED", headers = mapOf("Retry-After" to "60"))),
            Options(retries = 3, maxWaitMillis = 1000),
        )
        val refused = assertFailsWith<RateLimited> { acyka.genres() }
        assertEquals(60, refused.retryAfter)
        assertEquals(1, asked.size)
    }

    @Test
    fun `the pace the server sets is readable afterwards`() = runTest {
        val acyka = client(
            mutableListOf(
                ok(
                    """{"genres":[]}""",
                    mapOf(
                        "X-RateLimit-Limit" to "60",
                        "X-RateLimit-Remaining" to "58",
                        "X-RateLimit-Reset" to "31",
                        "X-Query-Cost" to "12",
                    ),
                )
            )
        )
        acyka.genres()
        assertEquals(Pace(60, 58, 31, 12), acyka.pace)
    }

    @Test
    fun `a refusal on its merits is not retried`() = runTest {
        val acyka = client(mutableListOf(no(400, "TOO_EXPENSIVE")))
        assertFailsWith<Invalid> { acyka.genres() }
        assertEquals(1, asked.size)
    }

    /** An auth that hands out a new token each time it is forgotten. */
    private class Renewing : Auth {
        var refreshes = 0
        private var n = 0

        override suspend fun fresh(): String = "acya_$n"

        override suspend fun forget() {
            n += 1
            refreshes += 1
        }
    }

    @Test
    fun `a token that expired mid-flight is refreshed once and retried once`() = runTest {
        val auth = Renewing()
        val acyka = client(
            mutableListOf(
                no(401, "UNAUTHENTICATED"),
                ok("""{"genres":[]}"""),
            ),
            Options(retries = 0),
            auth,
        )

        acyka.genres()

        assertEquals(1, auth.refreshes)
        assertEquals(
            listOf("Bearer acya_0", "Bearer acya_1"),
            asked.map { it.headers["Authorization"] },
        )
    }

    @Test
    fun `and a second 401 is raised rather than refreshed again`() = runTest {
        // The credential is wrong rather than stale; refreshing produces the
        // same one and the loop would never end.
        val auth = Renewing()
        val acyka = client(
            mutableListOf(
                no(401, "UNAUTHENTICATED"),
                no(401, "UNAUTHENTICATED"),
            ),
            Options(retries = 0),
            auth,
        )

        assertFailsWith<Unauthenticated> { acyka.genres() }
        assertEquals(1, auth.refreshes)
        assertEquals(2, asked.size)
    }

    @Test
    fun `a person whose token was refused is not signed out`() = runTest {
        // What is thrown away is the token that was refused, and not the one that
        // gets another.
        val kept = mutableListOf<Tokens>()
        val oauth = HttpClient(
            MockEngine { request ->
                val form = (request.body as io.ktor.client.request.forms.FormDataContent).formData
                assertEquals("acyr_old", form["refresh_token"])
                respond(
                    """{"access_token":"acya_new","refresh_token":"acyr_new"}""",
                    headers = headersOf("Content-Type", "application/json"),
                )
            }
        ) { install(ContentNegotiation) { json(Json) } }
        val auth = UserToken("acy_x", Tokens("acya_old", refreshToken = "acyr_old"), keep = { kept += it }, http = oauth)
        val acyka = client(mutableListOf(no(401, "UNAUTHENTICATED"), ok("""{"genres":["Drama"]}""")), auth = auth)

        assertEquals(listOf("Drama"), acyka.genres())
        assertEquals("acyr_new", kept.single().refreshToken)
        assertEquals(listOf("Bearer acya_old", "Bearer acya_new"), asked.map { it.headers["Authorization"] })
    }
}
