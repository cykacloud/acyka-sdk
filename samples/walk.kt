package samples.walk

import cc.acyka.api.Acyka

suspend fun walk(acyka: Acyka) {
    // show
    acyka.catalogAll(genres = listOf("Drama"), minScore = 8.0).collect { println(it.name) }

    // or a page by hand: `next` goes back as `after`
    val page = acyka.catalog(genres = listOf("Drama"), first = 20)
    val more = page.next?.let { acyka.catalog(genres = listOf("Drama"), first = 20, after = it) }
    // end
    println(more)
}
