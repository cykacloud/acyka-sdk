// Generated from the schema. Do not edit.

package cc.acyka.api

import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.flow

/** What can be asked, one method to a question. */
public abstract class Methods internal constructor(internal val core: Core) {
    /**
     * One anime, by its `id` or by its number on Shikimori. Give one of the two.
     *
     * Needs `catalog:read`.
     *
     * @param id The thing's `id`, as an answer gave it.
     *
     * @param shikimoriId Its number on Shikimori, and in its address on acyka.cc.
     *
     * @param lang The language of names and texts. `EN` when left out.
     */
    public suspend fun anime(id: String? = null, shikimoriId: Int? = null, lang: Lang? = null): Anime =
        core.ask(Documents.anime) {
            give("id", id)
            give("shikimoriId", shikimoriId)
            give("lang", lang)
        }

    /**
     * The catalogue, a page at a time. Every filter narrows; without any it is
     * everything, the most watched first.
     *
     * Needs `catalog:read`.
     *
     * @param text In any of its names.
     *
     * @param kinds Any of these.
     *
     * @param statuses Any of these.
     *
     * @param genres All of these, by the names `genres` gives.
     *
     * @param ageRatings Any of these.
     *
     * @param minScore Scored this or better.
     *
     * @param yearFrom From this year on.
     *
     * @param yearTo Up to this year.
     *
     * @param hasPoster Only those with a poster.
     *
     * @param hideDonghua Leave out Chinese animation.
     *
     * @param hideCgi Leave out 3D animation.
     *
     * @param sort What comes first. `POPULAR` when left out.
     *
     * @param first How many, up to 100. `30` when left out.
     *
     * @param after Where to go on from: the `next` of the page before.
     *
     * @param lang The language of names and texts. `EN` when left out.
     */
    public suspend fun catalog(
        text: String? = null,
        kinds: List<AnimeKind>? = null,
        statuses: List<AiringStatus>? = null,
        genres: List<String>? = null,
        ageRatings: List<AgeRating>? = null,
        minScore: Double? = null,
        yearFrom: Int? = null,
        yearTo: Int? = null,
        hasPoster: Boolean? = null,
        hideDonghua: Boolean? = null,
        hideCgi: Boolean? = null,
        sort: AnimeSort? = null,
        first: Int? = null,
        after: String? = null,
        lang: Lang? = null,
    ): Page<AnimeCard> =
        core.ask(Documents.catalog) {
            give("text", text)
            give("kinds", kinds)
            give("statuses", statuses)
            give("genres", genres)
            give("ageRatings", ageRatings)
            give("minScore", minScore)
            give("yearFrom", yearFrom)
            give("yearTo", yearTo)
            give("hasPoster", hasPoster)
            give("hideDonghua", hideDonghua)
            give("hideCgi", hideCgi)
            give("sort", sort)
            give("first", first)
            give("after", after)
            give("lang", lang)
        }

    /** Every row of [catalog], a page at a time. */
    public fun catalogAll(
        text: String? = null,
        kinds: List<AnimeKind>? = null,
        statuses: List<AiringStatus>? = null,
        genres: List<String>? = null,
        ageRatings: List<AgeRating>? = null,
        minScore: Double? = null,
        yearFrom: Int? = null,
        yearTo: Int? = null,
        hasPoster: Boolean? = null,
        hideDonghua: Boolean? = null,
        hideCgi: Boolean? = null,
        sort: AnimeSort? = null,
        first: Int? = null,
        after: String? = null,
        lang: Lang? = null,
    ): Flow<AnimeCard> = flow {
        var at = after
        do {
            val page = catalog(
                text = text,
                kinds = kinds,
                statuses = statuses,
                genres = genres,
                ageRatings = ageRatings,
                minScore = minScore,
                yearFrom = yearFrom,
                yearTo = yearTo,
                hasPoster = hasPoster,
                hideDonghua = hideDonghua,
                hideCgi = hideCgi,
                sort = sort,
                first = first ?: 50,
                after = at,
                lang = lang,
            )
            page.forEach { emit(it) }
            at = page.next
        } while (at != null)
    }

    /**
     * How many anime `catalog` would go through with the same filters.
     *
     * Needs `catalog:read`.
     *
     * @param text In any of its names.
     *
     * @param kinds Any of these.
     *
     * @param statuses Any of these.
     *
     * @param genres All of these, by the names `genres` gives.
     *
     * @param ageRatings Any of these.
     *
     * @param minScore Scored this or better.
     *
     * @param yearFrom From this year on.
     *
     * @param yearTo Up to this year.
     *
     * @param hasPoster Only those with a poster.
     *
     * @param hideDonghua Leave out Chinese animation.
     *
     * @param hideCgi Leave out 3D animation.
     */
    public suspend fun animeCount(
        text: String? = null,
        kinds: List<AnimeKind>? = null,
        statuses: List<AiringStatus>? = null,
        genres: List<String>? = null,
        ageRatings: List<AgeRating>? = null,
        minScore: Double? = null,
        yearFrom: Int? = null,
        yearTo: Int? = null,
        hasPoster: Boolean? = null,
        hideDonghua: Boolean? = null,
        hideCgi: Boolean? = null,
    ): Int =
        core.ask(Documents.animeCount) {
            give("text", text)
            give("kinds", kinds)
            give("statuses", statuses)
            give("genres", genres)
            give("ageRatings", ageRatings)
            give("minScore", minScore)
            give("yearFrom", yearFrom)
            give("yearTo", yearTo)
            give("hasPoster", hasPoster)
            give("hideDonghua", hideDonghua)
            give("hideCgi", hideCgi)
        }

    /**
     * Something to watch, picked at random. A new one every time.
     *
     * Needs `catalog:read`.
     *
     * @param lang The language of names and texts. `EN` when left out.
     */
    public suspend fun randomAnime(lang: Lang? = null): Anime =
        core.ask(Documents.randomAnime) {
            give("lang", lang)
        }

    /**
     * Every genre the catalogue has, by the names `catalog` takes.
     *
     * Needs `catalog:read`.
     *
     * @param lang The language of names and texts. `EN` when left out.
     */
    public suspend fun genres(lang: Lang? = null): List<String> =
        core.ask(Documents.genres) {
            give("lang", lang)
        }

    /**
     * The episodes of the coming week, in the order they air.
     *
     * Needs `catalog:read`.
     *
     * @param lang The language of names and texts. `EN` when left out.
     */
    public suspend fun schedule(lang: Lang? = null): List<Airing> =
        core.ask(Documents.schedule) {
            give("lang", lang)
        }

    /**
     * One text, looked for among anime, characters and people at once. People with
     * an account are `searchUsers`.
     *
     * Needs `catalog:read`.
     *
     * @param text What to look for.
     *
     * @param lang The language of names and texts. `EN` when left out.
     */
    public suspend fun search(text: String, lang: Lang? = null): SearchResult =
        core.ask(Documents.search) {
            give("text", text)
            give("lang", lang)
        }

    /**
     * The characters of an anime, the main ones first, and who voiced them.
     *
     * Needs `catalog:read`.
     *
     * @param id The thing's `id`, as an answer gave it.
     *
     * @param first How many on a page, up to 100. `30` when left out.
     *
     * @param after Where to go on from: the `next` of the page before.
     *
     * @param lang The language of names and texts. `EN` when left out.
     */
    public suspend fun animeCharacters(
        id: String,
        first: Int? = null,
        after: String? = null,
        lang: Lang? = null,
    ): Page<CharacterCredit> =
        core.ask(Documents.animeCharacters) {
            give("id", id)
            give("first", first)
            give("after", after)
            give("lang", lang)
        }

    /** Every row of [animeCharacters], a page at a time. */
    public fun animeCharactersAll(
        id: String,
        first: Int? = null,
        after: String? = null,
        lang: Lang? = null,
    ): Flow<CharacterCredit> = flow {
        var at = after
        do {
            val page = animeCharacters(
                id = id,
                first = first ?: 50,
                after = at,
                lang = lang,
            )
            page.forEach { emit(it) }
            at = page.next
        } while (at != null)
    }

    /**
     * Who made an anime, and what each of them did.
     *
     * Needs `catalog:read`.
     *
     * @param id The thing's `id`, as an answer gave it.
     *
     * @param first How many on a page, up to 100. `30` when left out.
     *
     * @param after Where to go on from: the `next` of the page before.
     *
     * @param lang The language of names and texts. `EN` when left out.
     */
    public suspend fun animeStaff(
        id: String,
        first: Int? = null,
        after: String? = null,
        lang: Lang? = null,
    ): Page<StaffCredit> =
        core.ask(Documents.animeStaff) {
            give("id", id)
            give("first", first)
            give("after", after)
            give("lang", lang)
        }

    /** Every row of [animeStaff], a page at a time. */
    public fun animeStaffAll(
        id: String,
        first: Int? = null,
        after: String? = null,
        lang: Lang? = null,
    ): Flow<StaffCredit> = flow {
        var at = after
        do {
            val page = animeStaff(
                id = id,
                first = first ?: 50,
                after = at,
                lang = lang,
            )
            page.forEach { emit(it) }
            at = page.next
        } while (at != null)
    }

    /**
     * The whole franchise by year, this anime included.
     *
     * Needs `catalog:read`.
     *
     * @param id The thing's `id`, as an answer gave it.
     *
     * @param lang The language of names and texts. `EN` when left out.
     */
    public suspend fun animeFranchise(id: String, lang: Lang? = null): List<FranchiseEntry> =
        core.ask(Documents.animeFranchise) {
            give("id", id)
            give("lang", lang)
        }

    /**
     * Up to twelve anime like this one, the closest first.
     *
     * Needs `catalog:read`.
     *
     * @param id The thing's `id`, as an answer gave it.
     *
     * @param lang The language of names and texts. `EN` when left out.
     */
    public suspend fun similarAnime(id: String, lang: Lang? = null): List<AnimeCard> =
        core.ask(Documents.similarAnime) {
            give("id", id)
            give("lang", lang)
        }

    /**
     * Frames from each episode. Episodes without any are left out.
     *
     * Needs `catalog:read`.
     *
     * @param id The thing's `id`, as an answer gave it.
     */
    public suspend fun episodeFrames(id: String): List<EpisodeFrames> =
        core.ask(Documents.episodeFrames) {
            give("id", id)
        }

    /**
     * One character, and everybody who voiced them.
     *
     * Needs `catalog:read`.
     *
     * @param id The thing's `id`, as an answer gave it.
     *
     * @param lang The language of names and texts. `EN` when left out.
     */
    public suspend fun character(id: String, lang: Lang? = null): Character =
        core.ask(Documents.character) {
            give("id", id)
            give("lang", lang)
        }

    /**
     * The anime a character is in, the most watched first.
     *
     * Needs `catalog:read`.
     *
     * @param id The thing's `id`, as an answer gave it.
     *
     * @param first How many on a page, up to 100. `30` when left out.
     *
     * @param after Where to go on from: the `next` of the page before.
     *
     * @param lang The language of names and texts. `EN` when left out.
     */
    public suspend fun characterAnime(
        id: String,
        first: Int? = null,
        after: String? = null,
        lang: Lang? = null,
    ): Page<Appearance> =
        core.ask(Documents.characterAnime) {
            give("id", id)
            give("first", first)
            give("after", after)
            give("lang", lang)
        }

    /** Every row of [characterAnime], a page at a time. */
    public fun characterAnimeAll(
        id: String,
        first: Int? = null,
        after: String? = null,
        lang: Lang? = null,
    ): Flow<Appearance> = flow {
        var at = after
        do {
            val page = characterAnime(
                id = id,
                first = first ?: 50,
                after = at,
                lang = lang,
            )
            page.forEach { emit(it) }
            at = page.next
        } while (at != null)
    }

    /**
     * Somebody who made an anime or voiced a character.
     *
     * Needs `catalog:read`.
     *
     * @param id The thing's `id`, as an answer gave it.
     *
     * @param lang The language of names and texts. `EN` when left out.
     */
    public suspend fun person(id: String, lang: Lang? = null): Person =
        core.ask(Documents.person) {
            give("id", id)
            give("lang", lang)
        }

    /**
     * The anime somebody worked on, the most watched first, and as what.
     *
     * Needs `catalog:read`.
     *
     * @param id The thing's `id`, as an answer gave it.
     *
     * @param first How many on a page, up to 100. `30` when left out.
     *
     * @param after Where to go on from: the `next` of the page before.
     *
     * @param lang The language of names and texts. `EN` when left out.
     */
    public suspend fun personAnime(
        id: String,
        first: Int? = null,
        after: String? = null,
        lang: Lang? = null,
    ): Page<Appearance> =
        core.ask(Documents.personAnime) {
            give("id", id)
            give("first", first)
            give("after", after)
            give("lang", lang)
        }

    /** Every row of [personAnime], a page at a time. */
    public fun personAnimeAll(
        id: String,
        first: Int? = null,
        after: String? = null,
        lang: Lang? = null,
    ): Flow<Appearance> = flow {
        var at = after
        do {
            val page = personAnime(
                id = id,
                first = first ?: 50,
                after = at,
                lang = lang,
            )
            page.forEach { emit(it) }
            at = page.next
        } while (at != null)
    }

    /**
     * The characters somebody voiced, and in what.
     *
     * Needs `catalog:read`.
     *
     * @param id The thing's `id`, as an answer gave it.
     *
     * @param first How many on a page, up to 100. `30` when left out.
     *
     * @param after Where to go on from: the `next` of the page before.
     *
     * @param lang The language of names and texts. `EN` when left out.
     */
    public suspend fun personRoles(
        id: String,
        first: Int? = null,
        after: String? = null,
        lang: Lang? = null,
    ): Page<VoicedRole> =
        core.ask(Documents.personRoles) {
            give("id", id)
            give("first", first)
            give("after", after)
            give("lang", lang)
        }

    /** Every row of [personRoles], a page at a time. */
    public fun personRolesAll(
        id: String,
        first: Int? = null,
        after: String? = null,
        lang: Lang? = null,
    ): Flow<VoicedRole> = flow {
        var at = after
        do {
            val page = personRoles(
                id = id,
                first = first ?: 50,
                after = at,
                lang = lang,
            )
            page.forEach { emit(it) }
            at = page.next
        } while (at != null)
    }

    /**
     * The person who signed in to your application.
     *
     * Needs `profile` or `social:read`.
     *
     * @param lang The language of names and texts. `EN` when left out.
     */
    public suspend fun viewer(lang: Lang? = null): User =
        core.ask(Documents.viewer) {
            give("lang", lang)
        }

    /**
     * Where to write to them, and whether they have shown that the address is
     * theirs.
     *
     * Needs `email`.
     */
    public suspend fun viewerEmail(): ViewerEmail =
        core.ask(Documents.viewerEmail)

    /**
     * Every list they own or are a member of, the private ones too.
     *
     * Needs `lists:read`.
     */
    public suspend fun viewerLists(): List<AnimeListCard> =
        core.ask(Documents.viewerLists)

    /**
     * Other people's lists they keep saved, the latest saved first.
     *
     * Needs `lists:read`.
     */
    public suspend fun viewerSavedLists(): List<AnimeListCard> =
        core.ask(Documents.viewerSavedLists)

    /**
     * The anime they keep, the latest change first: everything, or one status.
     *
     * Needs `lists:read`.
     *
     * @param status The status it is under.
     *
     * @param first How many on a page, up to 100. `30` when left out.
     *
     * @param after Where to go on from: the `next` of the page before.
     *
     * @param lang The language of names and texts. `EN` when left out.
     */
    public suspend fun viewerAnime(
        status: WatchStatus? = null,
        first: Int? = null,
        after: String? = null,
        lang: Lang? = null,
    ): Page<Entry> =
        core.ask(Documents.viewerAnime) {
            give("status", status)
            give("first", first)
            give("after", after)
            give("lang", lang)
        }

    /** Every row of [viewerAnime], a page at a time. */
    public fun viewerAnimeAll(
        status: WatchStatus? = null,
        first: Int? = null,
        after: String? = null,
        lang: Lang? = null,
    ): Flow<Entry> = flow {
        var at = after
        do {
            val page = viewerAnime(
                status = status,
                first = first ?: 50,
                after = at,
                lang = lang,
            )
            page.forEach { emit(it) }
            at = page.next
        } while (at != null)
    }

    /**
     * What they have about one anime: a status, an episode, a score. Nothing when
     * there is none of it.
     *
     * Needs `lists:read`.
     *
     * @param animeId The anime's `id`, as an answer gave it.
     *
     * @param lang The language of names and texts. `EN` when left out.
     */
    public suspend fun viewerEntry(animeId: String, lang: Lang? = null): Entry? =
        core.ask(Documents.viewerEntry) {
            give("animeId", animeId)
            give("lang", lang)
        }

    /**
     * What they wrote, the newest first.
     *
     * Needs `social:read`.
     *
     * @param first How many on a page, up to 100. `30` when left out.
     *
     * @param after Where to go on from: the `next` of the page before.
     *
     * @param lang The language of names and texts. `EN` when left out.
     */
    public suspend fun viewerPosts(first: Int? = null, after: String? = null, lang: Lang? = null): Page<Post> =
        core.ask(Documents.viewerPosts) {
            give("first", first)
            give("after", after)
            give("lang", lang)
        }

    /** Every row of [viewerPosts], a page at a time. */
    public fun viewerPostsAll(first: Int? = null, after: String? = null, lang: Lang? = null): Flow<Post> = flow {
        var at = after
        do {
            val page = viewerPosts(
                first = first ?: 50,
                after = at,
                lang = lang,
            )
            page.forEach { emit(it) }
            at = page.next
        } while (at != null)
    }

    /**
     * What the people they follow wrote, the newest first.
     *
     * Needs `social:read`.
     *
     * @param first How many on a page, up to 100. `30` when left out.
     *
     * @param after Where to go on from: the `next` of the page before.
     *
     * @param lang The language of names and texts. `EN` when left out.
     */
    public suspend fun viewerFeed(first: Int? = null, after: String? = null, lang: Lang? = null): Page<Post> =
        core.ask(Documents.viewerFeed) {
            give("first", first)
            give("after", after)
            give("lang", lang)
        }

    /** Every row of [viewerFeed], a page at a time. */
    public fun viewerFeedAll(first: Int? = null, after: String? = null, lang: Lang? = null): Flow<Post> = flow {
        var at = after
        do {
            val page = viewerFeed(
                first = first ?: 50,
                after = at,
                lang = lang,
            )
            page.forEach { emit(it) }
            at = page.next
        } while (at != null)
    }

    /**
     * How they voted on a post: 1, -1, or 0.
     *
     * Needs `social:read`.
     *
     * @param postId The post's `id`.
     */
    public suspend fun viewerVote(postId: String): Int =
        core.ask(Documents.viewerVote) {
            give("postId", postId)
        }

    /**
     * Put an anime under a status, or take it out from under one with `null`. The
     * episode and the score stay.
     *
     * Needs `lists:write`.
     *
     * @param animeId The anime's `id`, as an answer gave it.
     *
     * @param status It has to be written, even when it is `null`.
     *
     * @param lang The language of names and texts. `EN` when left out.
     */
    public suspend fun setStatus(animeId: String, status: WatchStatus?, lang: Lang? = null): Entry =
        core.ask(Documents.setStatus) {
            give("animeId", animeId)
            write("status", status)
            give("lang", lang)
        }

    /**
     * Say which episode the person has watched up to. The first episode of an
     * anime with no status, or a planned one, makes it `WATCHING`.
     *
     * Needs `lists:write`.
     *
     * @param animeId The anime's `id`, as an answer gave it.
     *
     * @param episode The last episode watched.
     *
     * @param rewatching Whether they have seen it before.
     *
     * @param lang The language of names and texts. `EN` when left out.
     */
    public suspend fun setProgress(
        animeId: String,
        episode: Int,
        rewatching: Boolean? = null,
        lang: Lang? = null,
    ): Entry =
        core.ask(Documents.setProgress) {
            give("animeId", animeId)
            give("episode", episode)
            give("rewatching", rewatching)
            give("lang", lang)
        }

    /**
     * Score an anime from 1 to 10, or take the score back with `null`.
     *
     * Needs `lists:write`.
     *
     * @param animeId The anime's `id`, as an answer gave it.
     *
     * @param score It has to be written, even when it is `null`.
     *
     * @param lang The language of names and texts. `EN` when left out.
     */
    public suspend fun rate(animeId: String, score: Int?, lang: Lang? = null): Entry =
        core.ask(Documents.rate) {
            give("animeId", animeId)
            write("score", score)
            give("lang", lang)
        }

    /**
     * A list by its `code`, the last part of its address. One you may not see is
     * like one that does not exist.
     *
     * Needs `lists:read` or `people:read`.
     *
     * @param code The last part of the list's address.
     */
    public suspend fun list(code: String): AnimeList =
        core.ask(Documents.list) {
            give("code", code)
        }

    /**
     * What is in a list.
     *
     * Needs `lists:read` or `people:read`.
     *
     * @param code The last part of the list's address.
     *
     * @param sort What comes first. `ARRANGED` when left out.
     *
     * @param text Only what has this in any of its names.
     *
     * @param first How many on a page, up to 100. `30` when left out.
     *
     * @param after Where to go on from: the `next` of the page before.
     *
     * @param lang The language of names and texts. `EN` when left out.
     */
    public suspend fun listItems(
        code: String,
        sort: ListSort? = null,
        text: String? = null,
        first: Int? = null,
        after: String? = null,
        lang: Lang? = null,
    ): Page<ListItem> =
        core.ask(Documents.listItems) {
            give("code", code)
            give("sort", sort)
            give("text", text)
            give("first", first)
            give("after", after)
            give("lang", lang)
        }

    /** Every row of [listItems], a page at a time. */
    public fun listItemsAll(
        code: String,
        sort: ListSort? = null,
        text: String? = null,
        first: Int? = null,
        after: String? = null,
        lang: Lang? = null,
    ): Flow<ListItem> = flow {
        var at = after
        do {
            val page = listItems(
                code = code,
                sort = sort,
                text = text,
                first = first ?: 50,
                after = at,
                lang = lang,
            )
            page.forEach { emit(it) }
            at = page.next
        } while (at != null)
    }

    /**
     * What is said under a list, the newest first.
     *
     * Needs `people:read`.
     *
     * @param code The last part of the list's address.
     *
     * @param first How many on a page, up to 100. `30` when left out.
     *
     * @param after Where to go on from: the `next` of the page before.
     *
     * @param lang The language of names and texts. `EN` when left out.
     */
    public suspend fun listComments(
        code: String,
        first: Int? = null,
        after: String? = null,
        lang: Lang? = null,
    ): Page<Post> =
        core.ask(Documents.listComments) {
            give("code", code)
            give("first", first)
            give("after", after)
            give("lang", lang)
        }

    /** Every row of [listComments], a page at a time. */
    public fun listCommentsAll(
        code: String,
        first: Int? = null,
        after: String? = null,
        lang: Lang? = null,
    ): Flow<Post> = flow {
        var at = after
        do {
            val page = listComments(
                code = code,
                first = first ?: 50,
                after = at,
                lang = lang,
            )
            page.forEach { emit(it) }
            at = page.next
        } while (at != null)
    }

    /**
     * Make a list. It is private until it is made public.
     *
     * Needs `lists:write`.
     *
     * @param name Without one it is shown as its status.
     *
     * @param status The status everything in it will have. Leave it out for a list
     * of your own kind.
     *
     * @param color `#RRGGBB`. Without one it gets the colour of its status.
     */
    public suspend fun createList(name: String? = null, status: WatchStatus? = null, color: String? = null): AnimeList =
        core.ask(Documents.createList) {
            give("name", name)
            give("status", status)
            give("color", color)
        }

    /**
     * Change what a list is called, says and looks like, and who sees it. What is
     * left out stays.
     *
     * Needs `lists:write`.
     *
     * @param id The thing's `id`, as an answer gave it.
     *
     * @param name An empty text takes the name off.
     *
     * @param about What it says about itself.
     *
     * @param color `#RRGGBB`.
     *
     * @param public Whether everybody may see it.
     */
    public suspend fun updateList(
        id: String,
        name: String? = null,
        about: String? = null,
        color: String? = null,
        public: Boolean? = null,
    ): AnimeList =
        core.ask(Documents.updateList) {
            give("id", id)
            give("name", name)
            give("about", about)
            give("color", color)
            give("public", public)
        }

    /**
     * Delete a list with everything in it. Answers with its `id`.
     *
     * Needs `lists:write`.
     *
     * @param id The thing's `id`, as an answer gave it.
     */
    public suspend fun deleteList(id: String): String =
        core.ask(Documents.deleteList) {
            give("id", id)
        }

    /**
     * Put an anime in a list. When it is there already, only the note changes. An
     * anime has one status, so putting it in a status list takes it out of the
     * others.
     *
     * Needs `lists:write`.
     *
     * @param listId The list's `id`, not the `code` in its address.
     *
     * @param animeId The anime's `id`, as an answer gave it.
     *
     * @param note A word about why it is there.
     */
    public suspend fun addToList(listId: String, animeId: String, note: String? = null): AnimeList =
        core.ask(Documents.addToList) {
            give("listId", listId)
            give("animeId", animeId)
            give("note", note)
        }

    /**
     * Take an anime out of a list. One that is not there is not an error.
     *
     * Needs `lists:write`.
     *
     * @param listId The list's `id`, not the `code` in its address.
     *
     * @param animeId The anime's `id`, as an answer gave it.
     */
    public suspend fun removeFromList(listId: String, animeId: String): AnimeList =
        core.ask(Documents.removeFromList) {
            give("listId", listId)
            give("animeId", animeId)
        }

    /**
     * Keep somebody's list among the person's saved ones.
     *
     * Needs `lists:write`.
     *
     * @param listId The list's `id`, not the `code` in its address.
     */
    public suspend fun saveList(listId: String): AnimeList =
        core.ask(Documents.saveList) {
            give("listId", listId)
        }

    /**
     * Take a list out of the saved ones. One that is not there is not an error.
     *
     * Needs `lists:write`.
     *
     * @param listId The list's `id`, not the `code` in its address.
     */
    public suspend fun unsaveList(listId: String): AnimeList =
        core.ask(Documents.unsaveList) {
            give("listId", listId)
        }

    /**
     * Say something under a list, or about one anime in it. The owner may have
     * closed it to answers.
     *
     * Needs `social:write`.
     *
     * @param listId The list's `id`, not the `code` in its address.
     *
     * @param text What to say.
     *
     * @param animeId The anime's `id`, as an answer gave it.
     *
     * @param lang The language of names and texts. `EN` when left out.
     */
    public suspend fun commentOnList(listId: String, text: String, animeId: String? = null, lang: Lang? = null): Post =
        core.ask(Documents.commentOnList) {
            give("listId", listId)
            give("text", text)
            give("animeId", animeId)
            give("lang", lang)
        }

    /**
     * Somebody's profile, by any name they go by.
     *
     * Needs `people:read`.
     *
     * @param nickname Any name they go by.
     *
     * @param lang The language of names and texts. `EN` when left out.
     */
    public suspend fun user(nickname: String, lang: Lang? = null): User =
        core.ask(Documents.user) {
            give("nickname", nickname)
            give("lang", lang)
        }

    /**
     * People with an account whose name has this text in it.
     *
     * Needs `catalog:read` and `people:read`.
     *
     * @param text What to look for.
     *
     * @param first How many on a page, up to 100. `4` when left out.
     */
    public suspend fun searchUsers(text: String, first: Int? = null): List<UserCard> =
        core.ask(Documents.searchUsers) {
            give("text", text)
            give("first", first)
        }

    /**
     * Somebody's lists in numbers. Nothing when they keep them to themselves.
     *
     * Needs `people:read`.
     *
     * @param nickname Any name they go by.
     */
    public suspend fun userStats(nickname: String): ListStats? =
        core.ask(Documents.userStats) {
            give("nickname", nickname)
        }

    /**
     * Somebody's lists that you may see, in the order they keep them.
     *
     * Needs `people:read`.
     *
     * @param nickname Any name they go by.
     *
     * @param first How many on a page, up to 100. `30` when left out.
     *
     * @param after Where to go on from: the `next` of the page before.
     */
    public suspend fun userLists(nickname: String, first: Int? = null, after: String? = null): Page<AnimeListCard> =
        core.ask(Documents.userLists) {
            give("nickname", nickname)
            give("first", first)
            give("after", after)
        }

    /** Every row of [userLists], a page at a time. */
    public fun userListsAll(nickname: String, first: Int? = null, after: String? = null): Flow<AnimeListCard> = flow {
        var at = after
        do {
            val page = userLists(
                nickname = nickname,
                first = first ?: 50,
                after = at,
            )
            page.forEach { emit(it) }
            at = page.next
        } while (at != null)
    }

    /**
     * Who follows somebody, the newest first. Refused when they hide it.
     *
     * Needs `people:read`.
     *
     * @param nickname Any name they go by.
     *
     * @param first How many on a page, up to 100. `30` when left out.
     *
     * @param after Where to go on from: the `next` of the page before.
     */
    public suspend fun userFollowers(nickname: String, first: Int? = null, after: String? = null): Page<UserCard> =
        core.ask(Documents.userFollowers) {
            give("nickname", nickname)
            give("first", first)
            give("after", after)
        }

    /** Every row of [userFollowers], a page at a time. */
    public fun userFollowersAll(nickname: String, first: Int? = null, after: String? = null): Flow<UserCard> = flow {
        var at = after
        do {
            val page = userFollowers(
                nickname = nickname,
                first = first ?: 50,
                after = at,
            )
            page.forEach { emit(it) }
            at = page.next
        } while (at != null)
    }

    /**
     * Whom somebody follows, the newest first. Refused when they hide it.
     *
     * Needs `people:read`.
     *
     * @param nickname Any name they go by.
     *
     * @param first How many on a page, up to 100. `30` when left out.
     *
     * @param after Where to go on from: the `next` of the page before.
     */
    public suspend fun userFollowing(nickname: String, first: Int? = null, after: String? = null): Page<UserCard> =
        core.ask(Documents.userFollowing) {
            give("nickname", nickname)
            give("first", first)
            give("after", after)
        }

    /** Every row of [userFollowing], a page at a time. */
    public fun userFollowingAll(nickname: String, first: Int? = null, after: String? = null): Flow<UserCard> = flow {
        var at = after
        do {
            val page = userFollowing(
                nickname = nickname,
                first = first ?: 50,
                after = at,
            )
            page.forEach { emit(it) }
            at = page.next
        } while (at != null)
    }

    /**
     * What people wrote, the newest first: everybody, one person, or about one
     * anime. Give at most one of the two. Answers are in `replies`.
     *
     * Needs `people:read` or `social:read`.
     *
     * @param author By any name they go by.
     *
     * @param animeId The anime's `id`, as an answer gave it.
     *
     * @param first How many on a page, up to 100. `30` when left out.
     *
     * @param after Where to go on from: the `next` of the page before.
     *
     * @param lang The language of names and texts. `EN` when left out.
     */
    public suspend fun posts(
        author: String? = null,
        animeId: String? = null,
        first: Int? = null,
        after: String? = null,
        lang: Lang? = null,
    ): Page<Post> =
        core.ask(Documents.posts) {
            give("author", author)
            give("animeId", animeId)
            give("first", first)
            give("after", after)
            give("lang", lang)
        }

    /** Every row of [posts], a page at a time. */
    public fun postsAll(
        author: String? = null,
        animeId: String? = null,
        first: Int? = null,
        after: String? = null,
        lang: Lang? = null,
    ): Flow<Post> = flow {
        var at = after
        do {
            val page = posts(
                author = author,
                animeId = animeId,
                first = first ?: 50,
                after = at,
                lang = lang,
            )
            page.forEach { emit(it) }
            at = page.next
        } while (at != null)
    }

    /**
     * One post. One that is gone, or that you may not see, is like one that never
     * was.
     *
     * Needs `people:read` or `social:read`.
     *
     * @param id The thing's `id`, as an answer gave it.
     *
     * @param lang The language of names and texts. `EN` when left out.
     */
    public suspend fun post(id: String, lang: Lang? = null): Post =
        core.ask(Documents.post) {
            give("id", id)
            give("lang", lang)
        }

    /**
     * The answers under a post, the newest first.
     *
     * Needs `people:read` or `social:read`.
     *
     * @param postId The post's `id`.
     *
     * @param first How many on a page, up to 100. `30` when left out.
     *
     * @param after Where to go on from: the `next` of the page before.
     *
     * @param lang The language of names and texts. `EN` when left out.
     */
    public suspend fun replies(
        postId: String,
        first: Int? = null,
        after: String? = null,
        lang: Lang? = null,
    ): Page<Post> =
        core.ask(Documents.replies) {
            give("postId", postId)
            give("first", first)
            give("after", after)
            give("lang", lang)
        }

    /** Every row of [replies], a page at a time. */
    public fun repliesAll(
        postId: String,
        first: Int? = null,
        after: String? = null,
        lang: Lang? = null,
    ): Flow<Post> = flow {
        var at = after
        do {
            val page = replies(
                postId = postId,
                first = first ?: 50,
                after = at,
                lang = lang,
            )
            page.forEach { emit(it) }
            at = page.next
        } while (at != null)
    }

    /**
     * Posts that have this text in them, the newest first.
     *
     * Needs `catalog:read` and `people:read` or `catalog:read` and `social:read`.
     *
     * @param text What to look for.
     *
     * @param first How many on a page, up to 100. `3` when left out.
     *
     * @param lang The language of names and texts. `EN` when left out.
     */
    public suspend fun searchPosts(text: String, first: Int? = null, lang: Lang? = null): List<Post> =
        core.ask(Documents.searchPosts) {
            give("text", text)
            give("first", first)
            give("lang", lang)
        }

    /**
     * Write a post: on the person's timeline, about an anime, or under another
     * post.
     *
     * Needs `social:write`.
     *
     * @param text What to look for.
     *
     * @param animeId The anime it is about.
     *
     * @param episode The episode it is about.
     *
     * @param replyTo The post it answers.
     *
     * @param lang The language of names and texts. `EN` when left out.
     */
    public suspend fun createPost(
        text: String,
        animeId: String? = null,
        episode: Int? = null,
        replyTo: String? = null,
        lang: Lang? = null,
    ): Post =
        core.ask(Documents.createPost) {
            give("text", text)
            give("animeId", animeId)
            give("episode", episode)
            give("replyTo", replyTo)
            give("lang", lang)
        }

    /**
     * Delete a post of the person's own. Answers with its `id`.
     *
     * Needs `social:write`.
     *
     * @param id The thing's `id`, as an answer gave it.
     */
    public suspend fun deletePost(id: String): String =
        core.ask(Documents.deletePost) {
            give("id", id)
        }

    /**
     * Vote on a post: 1 is up, -1 is down, 0 takes the vote back. Answers with the
     * vote.
     *
     * Needs `social:write`.
     *
     * @param postId The post's `id`.
     *
     * @param value 1, -1 or 0.
     */
    public suspend fun vote(postId: String, value: Int): Int =
        core.ask(Documents.vote) {
            give("postId", postId)
            give("value", value)
        }

    /**
     * Follow somebody. Following them already is not an error.
     *
     * Needs `social:write`.
     *
     * @param userId The person's `id`, not their nickname.
     */
    public suspend fun follow(userId: String): UserCard =
        core.ask(Documents.follow) {
            give("userId", userId)
        }

    /**
     * Stop following somebody. Not following them is not an error.
     *
     * Needs `social:write`.
     *
     * @param userId The person's `id`, not their nickname.
     */
    public suspend fun unfollow(userId: String): UserCard =
        core.ask(Documents.unfollow) {
            give("userId", userId)
        }
}
