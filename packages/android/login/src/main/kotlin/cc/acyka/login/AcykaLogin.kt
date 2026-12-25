package cc.acyka.login

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import androidx.activity.result.contract.ActivityResultContract

/**
 * What to ask for.
 *
 * There is no client secret here and no place for one: anybody can take an app
 * apart and read it. Your application in the console has to be a public one.
 */
public data class AcykaRequest @JvmOverloads constructor(
    val clientId: String,
    /** what your app will be able to do, as `acyka.dev` lists it */
    val scopes: List<String> = listOf("openid", "profile"),
    /** comes back inside `id_token`, when `openid` is asked for */
    val nonce: String? = null,
)

/** How it ended. */
public sealed interface AcykaAnswer {
    /**
     * The person said yes.
     *
     * [exchange] turns this into tokens right here. An app with a server of its
     * own can send it all four fields instead and let the server do that. The code
     * lives for a minute and works once.
     */
    public data class Code(
        val code: String,
        val verifier: String,
        val clientId: String,
        val redirectUri: String,
    ) : AcykaAnswer

    /** The person said no, or closed the screen. Nothing to report. */
    public data object Cancelled : AcykaAnswer

    /**
     * It could not be asked, and the reason is in the setup rather than in the
     * person. [description] is for your log; every [error] is explained at
     * acyka.dev/en/native/errors.
     */
    public data class Failed(val error: String, val description: String) : AcykaAnswer
}

/**
 * "Sign in with Acyka", as one activity result.
 *
 * ```
 * private val login = registerForActivityResult(AcykaLogin()) { answer -> … }
 * login.launch(AcykaRequest(clientId = "…"))
 * ```
 *
 * With the Acyka app on the phone the person sees its consent screen and comes
 * straight back. Without it, or with one too old to know this, the same question
 * opens in the browser. Your code does not see the difference.
 */
public class AcykaLogin : ActivityResultContract<AcykaRequest, AcykaAnswer>() {
    override fun createIntent(context: Context, input: AcykaRequest): Intent =
        Intent(context, LoginActivity::class.java)
            .putExtra(LoginActivity.CLIENT, input.clientId)
            .putExtra(LoginActivity.SCOPES, input.scopes.joinToString(" "))
            .putExtra(LoginActivity.NONCE, input.nonce)
            .putExtra(LoginActivity.REDIRECT, "https://${host(context)}/callback")

    override fun parseResult(resultCode: Int, intent: Intent?): AcykaAnswer {
        if (resultCode != Activity.RESULT_OK || intent == null) return AcykaAnswer.Cancelled
        intent.getStringExtra(LoginActivity.ERROR)?.let {
            return AcykaAnswer.Failed(it, intent.getStringExtra(LoginActivity.DESCRIPTION).orEmpty())
        }
        return AcykaAnswer.Code(
            code = intent.getStringExtra(LoginActivity.CODE) ?: return AcykaAnswer.Cancelled,
            verifier = intent.getStringExtra(LoginActivity.VERIFIER) ?: return AcykaAnswer.Cancelled,
            clientId = intent.getStringExtra(LoginActivity.CLIENT) ?: return AcykaAnswer.Cancelled,
            redirectUri = intent.getStringExtra(LoginActivity.REDIRECT) ?: return AcykaAnswer.Cancelled,
        )
    }

    private fun host(context: Context): String = context.packageManager
        .getApplicationInfo(context.packageName, PackageManager.GET_META_DATA)
        .metaData?.getString("cc.acyka.login.host")
        ?.removePrefix("https://")?.trimEnd('/')
        ?: error("The manifest has no cc.acyka.login.host: set manifestPlaceholders[\"acykaLoginHost\"] in build.gradle.kts")
}
