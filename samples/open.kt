package samples.open

// show
import cc.acyka.api.Acyka

suspend fun main() {
    val anime = Acyka().anime(shikimoriId = 52991)
    println("${anime.name} ${anime.episodes}")
}
// end
