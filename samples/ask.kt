package samples.ask

import cc.acyka.api.Acyka
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

suspend fun ask(acyka: Acyka) {
    // show
    val data = acyka.ask(
        "query Watch(\$id: Int!) { anime(shikimoriId: \$id) { name(lang: EN) episodes } }",
        buildJsonObject { put("id", 52991) },
    )
    // end
    println(data)
}
