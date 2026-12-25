package samples.first

// show
import cc.acyka.api.Acyka

suspend fun main() {
    val acyka = Acyka(System.getenv("ACYKA_ID"), System.getenv("ACYKA_SECRET"))

    val anime = acyka.anime(shikimoriId = 52991)
    println("${anime.name} ${anime.year} ${anime.score.value}")
}
// end
