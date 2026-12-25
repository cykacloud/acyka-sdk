// Generated from the schema. Do not edit.

package cc.acyka.api

import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.decodeFromJsonElement

/** One page of a list. */
@Serializable
public data class Page<T>(
    public val nodes: List<T>,
    /** Where the page after this one starts; null on the last. */
    public val next: String? = null,
) : Iterable<T> {
    override fun iterator(): Iterator<T> = nodes.iterator()
}

/** What a webhook carries. */
public sealed interface Event

/** Something this version has never heard of, as it came. */
public data class UnknownEvent(public val data: JsonElement) : Event

internal fun event(type: String, data: JsonElement): Event = when (type) {
    "episode.aired" -> Json.decodeFromJsonElement<EpisodeAired>(data)
    "list.item_added" -> Json.decodeFromJsonElement<ListItemAdded>(data)
    "list.item_removed" -> Json.decodeFromJsonElement<ListItemRemoved>(data)
    "anime.rated" -> Json.decodeFromJsonElement<AnimeRated>(data)
    "post.created" -> Json.decodeFromJsonElement<PostCreated>(data)
    "follow.added" -> Json.decodeFromJsonElement<FollowAdded>(data)
    "follow.removed" -> Json.decodeFromJsonElement<FollowRemoved>(data)
    else -> UnknownEvent(data)
}

/**
 * Whom an anime is for.
 *
 * One of `G`, `PG`, `PG_13`, `R`, `R_PLUS`, `RX`.
 *
 * `G`: Everybody..
 *
 * `PG`: Children, with a parent..
 *
 * `PG_13`: 13 and older..
 *
 * `R`: 17 and older..
 *
 * `R_PLUS`: 17 and older, with nudity..
 *
 * `RX`: 18 and older..
 */
public typealias AgeRating = String

/**
 * Where an anime is in its run.
 *
 * One of `ANNOUNCED`, `ONGOING`, `RELEASED`.
 */
public typealias AiringStatus = String

/**
 * What kind of anime it is.
 *
 * One of `TV`, `MOVIE`, `OVA`, `ONA`, `SPECIAL`, `TV_SPECIAL`, `MUSIC`,
 * `OTHER`.
 */
public typealias AnimeKind = String

/**
 * The order of the catalogue.
 *
 * One of `POPULAR`, `SCORE`, `NEWEST`, `TRENDING`.
 *
 * `POPULAR`: The most watched first..
 *
 * `SCORE`: The best scored first..
 *
 * `NEWEST`: The newest first..
 *
 * `TRENDING`: What people are watching now..
 */
public typealias AnimeSort = String

/**
 * What kind of file it is.
 *
 * One of `IMAGE`, `VIDEO`, `AUDIO`, `FILE`.
 */
public typealias AttachmentKind = String

/**
 * The language of a name or a text. What is missing in it comes in another.
 *
 * One of `EN`, `RU`, `UK`, `UZ`, `JA`.
 */
public typealias Lang = String

/**
 * The order of a list.
 *
 * One of `ARRANGED`, `NEWEST`, `OLDEST`, `SCORE`.
 *
 * `ARRANGED`: The way its owner arranged it..
 *
 * `NEWEST`: The latest added first..
 *
 * `OLDEST`: The first added first..
 *
 * `SCORE`: The best scored first..
 */
public typealias ListSort = String

/**
 * What an anime is under on somebody's list.
 *
 * One of `PLANNED`, `WATCHING`, `PAUSED`, `DONE`, `DROPPED`.
 */
public typealias WatchStatus = String

/**
 * An episode on the schedule.
 */
@Serializable
public data class Airing(
    public val episode: Int,
    /** The day it airs, in UTC. */
    public val date: String,
    /** It has aired already. */
    public val aired: Boolean,
    /** It can be watched on Acyka already. */
    public val available: Boolean,
    /** The moment it airs. `null` when only the day is known. */
    public val at: String? = null,
    public val anime: AnimeCard? = null,
)

/**
 * Everything about one anime that is not a list of its own.
 */
@Serializable
public data class Anime(
    public val id: String,
    /** Its number on Shikimori, and in its address on acyka.cc. */
    public val shikimoriId: Int,
    /** Its page on acyka.cc. */
    public val url: String,
    /** The name to show, in the language you ask for. */
    public val name: String,
    public val kind: AnimeKind,
    /** It is for adults only. People who have not switched 18+ on never get these. */
    public val adult: Boolean,
    public val score: Score,
    /** Every name it has. */
    public val names: AnimeNames,
    public val genres: List<String>,
    public val studios: List<String>,
    public val screenshots: List<String>,
    /** The other name, to show under the first. Never the same text twice. */
    public val originalName: String? = null,
    public val poster: String? = null,
    public val status: AiringStatus? = null,
    /** The year it began. */
    public val year: Int? = null,
    /** How many episodes it has. `null` when nobody knows yet. */
    public val episodes: Int? = null,
    public val description: String? = null,
    public val airedFrom: String? = null,
    public val airedTo: String? = null,
    /** How long one episode is, in minutes. */
    public val episodeMinutes: Int? = null,
    public val ageRating: AgeRating? = null,
)

/**
 * An anime as a list shows it.
 */
@Serializable
public data class AnimeCard(
    public val id: String,
    /** Its number on Shikimori, and in its address on acyka.cc. */
    public val shikimoriId: Int,
    /** Its page on acyka.cc. */
    public val url: String,
    /** The name to show, in the language you ask for. */
    public val name: String,
    public val kind: AnimeKind,
    /** It is for adults only. People who have not switched 18+ on never get these. */
    public val adult: Boolean,
    public val score: Score,
    /** The other name, to show under the first. Never the same text twice. */
    public val originalName: String? = null,
    public val poster: String? = null,
    public val status: AiringStatus? = null,
    /** The year it began. */
    public val year: Int? = null,
    /** How many episodes it has. `null` when nobody knows yet. */
    public val episodes: Int? = null,
)

/**
 * A list of anime, with an owner and sometimes with members.
 */
@Serializable
public data class AnimeList(
    public val id: String,
    /** The last part of its address. */
    public val code: String,
    /** Its page on acyka.cc. */
    public val url: String,
    /** `#RRGGBB`. */
    public val color: String,
    /** The three newest posters. */
    public val posters: List<String>,
    public val public: Boolean,
    /** How many anime are in it. */
    public val size: Int,
    public val about: String,
    public val createdAt: String,
    public val updatedAt: String,
    /** How many people keep it saved. */
    public val saves: Int,
    /** The eight genres most of it is, by the English names `genres` gives. */
    public val genres: List<String>,
    public val commentCount: Int,
    public val owner: UserCard,
    /** What the reader may do here. */
    public val rights: ListRights,
    /** Its named parts, in order. */
    public val groups: List<ListGroup>,
    /** `null` when nobody has named it: show it as its status. */
    public val name: String? = null,
    /** The status everything in it has. `null` for a list that is not about one. */
    public val status: WatchStatus? = null,
    public val cover: String? = null,
)

/**
 * A list as a page of lists shows it.
 */
@Serializable
public data class AnimeListCard(
    public val id: String,
    /** The last part of its address. */
    public val code: String,
    /** Its page on acyka.cc. */
    public val url: String,
    /** `#RRGGBB`. */
    public val color: String,
    /** The three newest posters. */
    public val posters: List<String>,
    public val public: Boolean,
    /** How many anime are in it. */
    public val size: Int,
    /** `null` when nobody has named it: show it as its status. */
    public val name: String? = null,
    /** The status everything in it has. `null` for a list that is not about one. */
    public val status: WatchStatus? = null,
    public val cover: String? = null,
)

/**
 * Every name an anime has.
 */
@Serializable
public data class AnimeNames(
    public val synonyms: List<String>,
    public val english: String? = null,
    public val romaji: String? = null,
    public val native: String? = null,
    public val russian: String? = null,
)

/**
 * Somebody scored an anime, or took the score back. The `data` of
 * `anime.rated`.
 */
@Serializable
public data class AnimeRated(
    /** The person's `id`, not their nickname. */
    public val userId: String,
    /** The anime's `id`, as an answer gave it. */
    public val animeId: String,
    /** Its number on Shikimori. */
    public val shikimoriId: Int,
    /** From 1 to 10. `null` when it was taken back. */
    public val score: Int? = null,
) : Event

/**
 * An anime somebody is in or worked on.
 */
@Serializable
public data class Appearance(
    /** What they were there: Main, Supporting, Director. */
    public val roles: List<String>,
    public val anime: AnimeCard,
)

/**
 * A file sent with a post.
 */
@Serializable
public data class Attachment(
    public val url: String,
    /** Its size in bytes. */
    public val bytes: Int,
    public val mime: String,
    /** `null` for a kind this schema has no word for. */
    public val kind: AttachmentKind? = null,
    /** The name it was sent under. */
    public val name: String? = null,
    /** In pixels. `null` for what is not a picture or a video. */
    public val width: Int? = null,
    public val height: Int? = null,
    /** How long it plays, in milliseconds. */
    public val durationMs: Int? = null,
)

/**
 * Somebody in an anime.
 */
@Serializable
public data class Character(
    public val id: String,
    public val shikimoriId: Int,
    /** Their page on acyka.cc. */
    public val url: String,
    public val name: String,
    /** How many anime they are in. */
    public val animeCount: Int,
    /** Everybody who voiced them, the Japanese voice first. */
    public val voices: List<Voice>,
    public val originalName: String? = null,
    public val poster: String? = null,
)

/**
 * A character as a list shows them.
 */
@Serializable
public data class CharacterCard(
    public val id: String,
    public val shikimoriId: Int,
    /** Their page on acyka.cc. */
    public val url: String,
    public val name: String,
    public val originalName: String? = null,
    public val poster: String? = null,
)

/**
 * A character in one anime.
 */
@Serializable
public data class CharacterCredit(
    /** One of the main characters. */
    public val main: Boolean,
    public val roles: List<String>,
    public val character: CharacterCard,
    /** Who voiced them in this anime, the Japanese voice first. */
    public val voices: List<Voice>,
)

/**
 * What somebody has about one anime: a status, an episode, a score.
 */
@Serializable
public data class Entry(
    /** The last episode watched. 0 before the first. */
    public val episode: Int,
    public val rewatching: Boolean,
    public val updatedAt: String,
    public val anime: AnimeCard,
    /** `null` when it is under no status and only watched or scored. */
    public val status: WatchStatus? = null,
    /** From 1 to 10. `null` until they score it. */
    public val score: Int? = null,
)

/**
 * An episode has aired and can be watched on Acyka. It is about the catalogue,
 * so every application hears it. The `data` of `episode.aired`.
 */
@Serializable
public data class EpisodeAired(
    /** The anime's `id`, as an answer gave it. */
    public val animeId: String,
    /** Its number on Shikimori. */
    public val shikimoriId: Int,
    /** The last episode watched. */
    public val episode: Int,
) : Event

/**
 * Frames from one episode.
 */
@Serializable
public data class EpisodeFrames(
    public val episode: Int,
    public val frames: List<String>,
)

/**
 * Somebody started following somebody. The `data` of `follow.added`.
 */
@Serializable
public data class FollowAdded(
    /** Who follows. */
    public val userId: String,
    /** Whom they follow. */
    public val followedId: String,
) : Event

/**
 * Somebody stopped following somebody. The `data` of `follow.removed`.
 */
@Serializable
public data class FollowRemoved(
    /** Who followed. */
    public val userId: String,
    /** Whom they followed. */
    public val followedId: String,
) : Event

/**
 * One anime of a franchise.
 */
@Serializable
public data class FranchiseEntry(
    /** The one you asked about. */
    public val current: Boolean,
    public val anime: AnimeCard,
)

/**
 * A named part of a list.
 */
@Serializable
public data class ListGroup(
    public val id: String,
    public val name: String,
    public val position: Int,
)

/**
 * An anime in a list.
 */
@Serializable
public data class ListItem(
    /** Its place in that part. */
    public val position: Int,
    public val addedAt: String,
    public val anime: AnimeCard,
    /** The part of the list it is in. `null` when it is in none. */
    public val groupId: String? = null,
    public val note: String? = null,
)

/**
 * Somebody put an anime in a list of theirs. The `data` of `list.item_added`.
 */
@Serializable
public data class ListItemAdded(
    /** Whose list it is. */
    public val userId: String,
    /** The `code` of the list. */
    public val listCode: String,
    /** The anime's `id`, as an answer gave it. */
    public val animeId: String,
    /** Its number on Shikimori. */
    public val shikimoriId: Int,
    /** The status the list is for. `null` for a list that is not about one. */
    public val status: WatchStatus? = null,
) : Event

/**
 * Somebody took an anime out of a list of theirs. The `data` of
 * `list.item_removed`.
 */
@Serializable
public data class ListItemRemoved(
    /** Whose list it is. */
    public val userId: String,
    /** The `code` of the list. */
    public val listCode: String,
    /** The anime's `id`, as an answer gave it. */
    public val animeId: String,
    /** Its number on Shikimori. */
    public val shikimoriId: Int,
    /** The status the list is for. `null` for a list that is not about one. */
    public val status: WatchStatus? = null,
) : Event

/**
 * What the reader may do to a list.
 */
@Serializable
public data class ListRights(
    public val owner: Boolean,
    public val member: Boolean,
    public val add: Boolean,
    public val remove: Boolean,
    public val arrange: Boolean,
    public val edit: Boolean,
)

/**
 * Somebody's lists in numbers.
 */
@Serializable
public data class ListStats(
    public val planned: Int,
    public val watching: Int,
    public val rewatching: Int,
    public val paused: Int,
    public val done: Int,
    public val dropped: Int,
    /** Episodes watched. */
    public val episodes: Int,
    /** Minutes watched. */
    public val minutes: Int,
    /** How many anime they scored. */
    public val rated: Int,
    /** The average of their scores. `null` when they gave none. */
    public val averageScore: Double? = null,
)

/**
 * Somebody who made an anime or voiced a character.
 */
@Serializable
public data class Person(
    public val id: String,
    public val shikimoriId: Int,
    /** Their page on acyka.cc. */
    public val url: String,
    public val name: String,
    public val voiceActor: Boolean,
    public val mangaka: Boolean,
    public val producer: Boolean,
    /** How many anime they worked on. */
    public val animeCount: Int,
    /** How many characters they voiced. */
    public val roleCount: Int,
    public val originalName: String? = null,
    public val poster: String? = null,
    /** Their name in Japanese script. */
    public val nativeName: String? = null,
    public val website: String? = null,
)

/**
 * Somebody as a list shows them.
 */
@Serializable
public data class PersonCard(
    public val id: String,
    public val shikimoriId: Int,
    /** Their page on acyka.cc. */
    public val url: String,
    public val name: String,
    public val originalName: String? = null,
    public val poster: String? = null,
)

/**
 * Something somebody wrote: on their timeline, about an anime, or under
 * another post.
 */
@Serializable
public data class Post(
    public val id: String,
    /** What is between two `||` is a spoiler: show it when it is asked for. */
    public val text: String,
    public val createdAt: String,
    public val likes: Int,
    /** Votes up less votes down. */
    public val score: Int,
    /** How many answers it has. */
    public val replies: Int,
    public val author: UserCard,
    /** Pictures, video and sound sent with it. */
    public val attachments: List<Attachment>,
    /** The episode it is about. */
    public val episode: Int? = null,
    /** The post it answers. */
    public val replyTo: String? = null,
    /** The anime it is about. */
    public val anime: AnimeCard? = null,
)

/**
 * Somebody wrote a post. The `data` of `post.created`.
 */
@Serializable
public data class PostCreated(
    /** The person's `id`, not their nickname. */
    public val userId: String,
    /** The post's `id`. */
    public val postId: String,
    /** What to look for. */
    public val text: String,
    /** The anime it is about. */
    public val animeId: String? = null,
    /** The episode it is about. */
    public val episode: Int? = null,
    /** The post it answers. */
    public val replyTo: String? = null,
) : Event

/**
 * An address somebody put on their page.
 */
@Serializable
public data class ProfileLink(
    /** Which site it is on: `github`, `telegram`, `site`. */
    public val service: String,
    /** Its address. Discord gives a page none, so there it is the name alone. */
    public val address: String,
    /** What they called it. */
    public val label: String? = null,
)

/**
 * What people think of an anime, out of ten.
 */
@Serializable
public data class Score(
    /** How many scores were given on Acyka. */
    public val votes: Int,
    /** The one number to show. `null` until there is something to count. */
    public val value: Double? = null,
    /** The average of the scores given on Acyka. */
    public val acyka: Double? = null,
    /** The score it has outside Acyka. */
    public val outside: Double? = null,
)

/**
 * What one text found.
 */
@Serializable
public data class SearchResult(
    public val text: String,
    /** The most watched first. */
    public val animes: List<AnimeCard>,
    public val characters: List<CharacterCard>,
    public val people: List<PersonCard>,
)

/**
 * Somebody's work on one anime.
 */
@Serializable
public data class StaffCredit(
    /** What they did: Director, Original Creator, Music. */
    public val roles: List<String>,
    public val person: PersonCard,
)

/**
 * Somebody's profile. What they keep to themselves is `null`.
 */
@Serializable
public data class User(
    public val id: String,
    public val nickname: String,
    /** Their page on acyka.cc. */
    public val url: String,
    /** Acyka has checked that they are who they say they are. */
    public val verified: Boolean,
    /** Other names they go by. */
    public val otherNames: List<String>,
    /** Where else they are, in their order. */
    public val links: List<ProfileLink>,
    public val avatar: String? = null,
    public val banner: String? = null,
    /** The line under their name. */
    public val bio: String? = null,
    /** The longer text on their page. */
    public val about: String? = null,
    public val joinedAt: String? = null,
    public val followerCount: Int? = null,
    public val followingCount: Int? = null,
    /** The signed-in person follows them. `null` when there is nobody signed in. */
    public val followedByViewer: Boolean? = null,
    /** They follow the signed-in person. `null` when there is nobody signed in. */
    public val followsViewer: Boolean? = null,
    public val counts: UserCounts? = null,
    /** The anime at the top of their page. */
    public val pinned: AnimeCard? = null,
)

/**
 * Somebody with an account, as a list shows them.
 */
@Serializable
public data class UserCard(
    public val id: String,
    public val nickname: String,
    /** Their page on acyka.cc. */
    public val url: String,
    /** Acyka has checked that they are who they say they are. */
    public val verified: Boolean,
    public val avatar: String? = null,
)

/**
 * How much somebody has on their lists.
 */
@Serializable
public data class UserCounts(
    public val animes: Int,
    /** Episodes they have marked as watched. */
    public val episodes: Int,
)

/**
 * The address of the person who signed in.
 */
@Serializable
public data class ViewerEmail(
    /** Where to write to them. `null` when they have none. */
    public val email: String? = null,
    /** They have shown that the address is theirs. */
    public val emailVerified: Boolean? = null,
)

/**
 * Who speaks for a character, and in which language.
 */
@Serializable
public data class Voice(
    public val person: PersonCard,
    /** A language tag: `ja` for the original. `null` when nobody has said. */
    public val language: String? = null,
)

/**
 * A character somebody voiced, and the anime it was in.
 */
@Serializable
public data class VoicedRole(
    public val character: CharacterCard,
    public val anime: AnimeCard,
)

/** Every permission an application can be granted for this. */
public val SCOPES: List<String> = listOf(
    "catalog:read",
    "email",
    "lists:read",
    "lists:write",
    "people:read",
    "profile",
    "social:read",
    "social:write",
)
