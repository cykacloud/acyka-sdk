package cc.acyka.example

import android.os.Bundle
import android.util.Log
import android.view.Gravity
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView
import androidx.activity.ComponentActivity
import androidx.lifecycle.lifecycleScope
import cc.acyka.login.AcykaAnswer
import cc.acyka.login.AcykaLogin
import cc.acyka.login.AcykaRequest
import cc.acyka.login.AcykaTokens
import cc.acyka.login.exchange
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONObject

class MainActivity : ComponentActivity() {
    private lateinit var status: TextView

    // show
    private val login = registerForActivityResult(AcykaLogin()) { answer ->
        when (answer) {
            is AcykaAnswer.Code -> finish(answer)
            AcykaAnswer.Cancelled -> say("Not signed in")
            is AcykaAnswer.Failed -> {
                Log.w("example", "${answer.error}: ${answer.description}")
                say(answer.error)
            }
        }
    }
    // end

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        status = TextView(this).apply { textSize = 20f; gravity = Gravity.CENTER; setPadding(48, 48, 48, 48) }
        val button = Button(this).apply { setText(R.string.sign_in) }
        // show
        button.setOnClickListener {
            login.launch(AcykaRequest(BuildConfig.ACYKA_CLIENT_ID, scopes = listOf("openid", "profile", "lists:read")))
        }
        // end
        setContentView(LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER
            addView(status)
            addView(button, LinearLayout.LayoutParams(LinearLayout.LayoutParams.WRAP_CONTENT, LinearLayout.LayoutParams.WRAP_CONTENT))
        })
    }

    // show
    private fun finish(code: AcykaAnswer.Code) {
        say("Signing in…")
        lifecycleScope.launch {
            try {
                val name = withContext(Dispatchers.IO) { nameOf(code.exchange()) }
                say("Hello, $name")
            } catch (error: IOException) {
                Log.w("example", error)
                say(error.message ?: "Something went wrong")
            }
        }
    }
    // end

    /** Who signed in. An app that keeps the tokens keeps them encrypted, and out of its backups. */
    private fun nameOf(tokens: AcykaTokens): String {
        val connection = URL("https://external.moe/oauth2/userinfo").openConnection() as HttpURLConnection
        connection.setRequestProperty("Authorization", "Bearer ${tokens.accessToken}")
        return JSONObject(connection.inputStream.bufferedReader().use { it.readText() }).getString("preferred_username")
    }

    private fun say(words: String) {
        status.text = words
    }
}
