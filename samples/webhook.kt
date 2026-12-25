package samples.webhook

// show
import cc.acyka.api.EpisodeAired
import cc.acyka.api.Webhooks

/** [body] is the bytes as they came, before any parsing; [signature] is `X-Acyka-Signature`. */
fun receive(body: ByteArray, signature: String?): Int {
    val delivery = try {
        Webhooks.verify(body, signature, System.getenv("ACYKA_WEBHOOK_SECRET"))
    } catch (bad: Webhooks.BadSignature) {
        return 400
    }
    val data = delivery.data
    if (data is EpisodeAired) println("episode ${data.episode} of ${data.shikimoriId}")
    return 204
}
// end
