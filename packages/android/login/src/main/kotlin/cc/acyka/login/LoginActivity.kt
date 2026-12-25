package cc.acyka.login

import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import androidx.browser.customtabs.CustomTabsClient
import androidx.browser.customtabs.CustomTabsIntent

/** Asks, waits under whoever is asked, and hands the answer back. It draws nothing of its own. */
internal class LoginActivity : Activity() {
    private var question: Question? = null
    private var asked = false
    /** the browser says nothing when its tab is closed; coming back without an answer is how it shows */
    private var inBrowser = false

    override fun onCreate(saved: Bundle?) {
        super.onCreate(saved)
        val clientId = intent.getStringExtra(CLIENT)
        if (clientId == null) {
            // an answer to a sign-in this process no longer remembers
            finish()
            return
        }
        val question = Question(
            clientId = clientId,
            redirectUri = intent.getStringExtra(REDIRECT).orEmpty(),
            scopes = intent.getStringExtra(SCOPES).orEmpty(),
            nonce = intent.getStringExtra(NONCE),
        )
        val verifier = saved?.getString(VERIFIER)
        val state = saved?.getString(STATE)
        this.question = if (verifier != null && state != null) question.copy(verifier = verifier, state = state) else question
        asked = saved?.getBoolean(ASKED) ?: false
        inBrowser = saved?.getBoolean(BROWSER) ?: false
    }

    override fun onSaveInstanceState(out: Bundle) {
        super.onSaveInstanceState(out)
        out.putString(VERIFIER, question?.verifier)
        out.putString(STATE, question?.state)
        out.putBoolean(ASKED, asked)
        out.putBoolean(BROWSER, inBrowser)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        val answer = intent.data ?: return
        answer(question?.read(answer.toString()) ?: AcykaAnswer.Cancelled)
    }

    override fun onResume() {
        super.onResume()
        if (isFinishing) return
        if (asked) {
            if (inBrowser) answer(AcykaAnswer.Cancelled)
            return
        }
        asked = true
        ask()
    }

    private fun ask() {
        val address = Uri.parse(question?.address ?: return)
        InstalledAcyka.opening(this, address)?.let {
            // for a result: this is how the system tells Acyka who is asking, and
            // how the answer comes back to this app and to no other
            @Suppress("DEPRECATION")
            if (runCatching { startActivityForResult(it, 1) }.isSuccess) return
        }
        inBrowser = true
        val tab = CustomTabsIntent.Builder().setShowTitle(true).build()
        // named, so that no other app offers itself for the address
        CustomTabsClient.getPackageName(this, null)?.let(tab.intent::setPackage)
        try {
            tab.launchUrl(this, address)
        } catch (_: ActivityNotFoundException) {
            answer(Question.failed("no_browser", "There is neither the Acyka app nor a browser on this device."))
        }
    }

    @Deprecated("Deprecated in Java")
    override fun onActivityResult(request: Int, result: Int, data: Intent?) {
        super.onActivityResult(request, result, data)
        val address = data?.data
        val refused = data?.getStringExtra("cc.acyka.login.error")
        answer(
            when {
                result == RESULT_OK && address != null -> question?.read(address.toString()) ?: AcykaAnswer.Cancelled
                refused != null -> Question.refused(refused)
                else -> AcykaAnswer.Cancelled
            },
        )
    }

    private fun answer(answer: AcykaAnswer) {
        when (answer) {
            is AcykaAnswer.Code -> setResult(
                RESULT_OK,
                Intent().putExtra(CODE, answer.code).putExtra(VERIFIER, answer.verifier)
                    .putExtra(CLIENT, answer.clientId).putExtra(REDIRECT, answer.redirectUri),
            )
            is AcykaAnswer.Failed -> setResult(RESULT_OK, Intent().putExtra(ERROR, answer.error).putExtra(DESCRIPTION, answer.description))
            AcykaAnswer.Cancelled -> setResult(RESULT_CANCELED)
        }
        finish()
    }

    companion object {
        const val CLIENT = "client"
        const val SCOPES = "scopes"
        const val NONCE = "nonce"
        const val REDIRECT = "redirect"
        const val CODE = "code"
        const val VERIFIER = "verifier"
        const val ERROR = "error"
        const val DESCRIPTION = "description"
        private const val STATE = "state"
        private const val ASKED = "asked"
        private const val BROWSER = "browser"
    }
}

/**
 * Where the browser brings the answer.
 *
 * Only an App Link gets here: the address is on a host whose
 * `/.well-known/assetlinks.json` names this app, so the system gives it to this
 * app and does not ask who else would like it.
 */
internal class CallbackActivity : Activity() {
    override fun onCreate(saved: Bundle?) {
        super.onCreate(saved)
        startActivity(
            Intent(this, LoginActivity::class.java).setData(intent.data)
                .addFlags(Intent.FLAG_ACTIVITY_CLEAR_TOP or Intent.FLAG_ACTIVITY_SINGLE_TOP),
        )
        finish()
    }
}
