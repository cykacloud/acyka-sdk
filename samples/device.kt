package samples.device

// show
import cc.acyka.api.Acyka
import cc.acyka.api.awaitDevice
import cc.acyka.api.startDevice

// end
suspend fun device(clientId: String) {
    // show
    val started = startDevice(clientId, scopes = listOf("profile", "lists:read"))
    println("open ${started.verificationUri} and type ${started.userCode}")

    val tokens = awaitDevice(clientId, started.deviceCode, started.interval)
    val theirs = Acyka(clientId, tokens)
    // end
    println(theirs.viewer())
}
