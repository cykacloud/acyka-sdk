package samples.person

import cc.acyka.api.Acyka
import cc.acyka.api.Tokens

fun save(tokens: Tokens): Unit = println(tokens.scopes)

suspend fun person(clientId: String, clientSecret: String, tokens: Tokens) {
    // show
    val theirs = Acyka(clientId, tokens, clientSecret, keep = { save(it) })

    val me = theirs.viewer()
    val anime = theirs.anime(shikimoriId = 52991)

    theirs.setStatus(animeId = anime.id, status = "WATCHING")
    theirs.setProgress(animeId = anime.id, episode = 4)
    theirs.rate(animeId = anime.id, score = 9)
    // end
    println(me)
}
