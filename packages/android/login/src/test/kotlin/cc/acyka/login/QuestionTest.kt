package cc.acyka.login

import java.net.URI
import java.net.URLDecoder
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class QuestionTest {
    private val callback = "https://app100001.login.acyka.dev/callback"
    private fun question(nonce: String? = null) = Question("client-1", callback, "openid lists:read", nonce)

    private fun said(address: String) = URI(address).rawQuery.split('&').associate {
        it.substringBefore('=') to URLDecoder.decode(it.substringAfter('='), "UTF-8")
    }

    @Test
    fun `asks for a code, with a challenge and a state, and never with a secret`() {
        val question = question(nonce = "n&1")
        val said = said(question.address)
        assertTrue(question.address.startsWith("https://acyka.cc/oauth/app?"))
        assertEquals("code", said["response_type"])
        assertEquals("client-1", said["client_id"])
        assertEquals(callback, said["redirect_uri"])
        assertEquals("openid lists:read", said["scope"])
        assertEquals("S256", said["code_challenge_method"])
        assertEquals(question.state, said["state"])
        assertEquals("n&1", said["nonce"])
        // the verifier stays here: whoever reads the address cannot spend the code
        assertFalse(question.address.contains(question.verifier))
    }

    /** RFC 7636, appendix B: the one pair everybody can check theirs against. */
    @Test
    fun `the challenge is the one the standard works out`() {
        assertEquals("E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM", Question.challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"))
    }

    @Test
    fun `every question is a new one`() {
        val one = question()
        val two = question()
        assertNotEquals(one.verifier, two.verifier)
        assertNotEquals(one.state, two.state)
        assertEquals(43, one.verifier.length)
    }

    @Test
    fun `a code comes back with what it takes to spend it`() {
        val question = question()
        assertEquals(
            AcykaAnswer.Code("c+1", question.verifier, "client-1", callback),
            question.read("$callback?code=c%2B1&state=${question.state}&iss=https%3A%2F%2Fexternal.moe"),
        )
    }

    @Test
    fun `a no is a no and not an error`() {
        val question = question()
        assertEquals(AcykaAnswer.Cancelled, question.read("$callback?error=access_denied&state=${question.state}"))
    }

    @Test
    fun `an error keeps its name and its reason`() {
        val question = question()
        val failed = question.read("$callback?error=invalid_scope&error_description=no+such+scope&state=${question.state}") as AcykaAnswer.Failed
        assertEquals("invalid_scope", failed.error)
        assertTrue(failed.description.startsWith("no such scope"))
        assertTrue(failed.description.endsWith("/native/errors#invalid-scope"))
    }

    @Test
    fun `an answer to another question is not spent`() {
        val question = question()
        for (answer in listOf(
            "$callback?code=c&state=${question().state}",
            "$callback?code=c",
            "https://app100002.login.acyka.dev/callback?code=c&state=${question.state}",
            "https://app100001.login.acyka.dev/callback/more?code=c&state=${question.state}",
            "acyka://callback?code=c&state=${question.state}",
            "not an address",
        )) assertEquals("state_mismatch", (question.read(answer) as AcykaAnswer.Failed).error)
    }

    @Test
    fun `what Acyka refuses is said in words a developer can look up`() {
        assertEquals("caller_unknown", (Question.refused("errors.oauthCallerUnknown") as AcykaAnswer.Failed).error)
        assertEquals("server_error", (Question.refused("errors.somethingNew") as AcykaAnswer.Failed).error)
    }

    @Test
    fun `tokens are read, and do not print themselves`() {
        val tokens = AcykaTokens.read("""{"access_token":"at","token_type":"Bearer","expires_in":3600,"scope":"openid profile","id_token":"it"}""")
        assertEquals("at", tokens.accessToken)
        assertEquals(listOf("openid", "profile"), tokens.scopes)
        assertEquals(null, tokens.refreshToken)
        assertFalse(tokens.toString().contains("at,"))
        assertFalse("$tokens".contains("accessToken"))
    }
}
