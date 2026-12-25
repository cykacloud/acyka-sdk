"""Generated from the schema. Do not edit."""

from __future__ import annotations

from collections.abc import Callable, Iterator
from dataclasses import dataclass
from typing import Any, Generic, TypeVar

T = TypeVar("T")


@dataclass(frozen=True, slots=True)
class Page(Generic[T]):
    """One page of a list."""

    nodes: list[T]
    #: where the page after this one starts; ``None`` on the last
    next: str | None = None

    @classmethod
    def _parse(cls, raw: Any, row: Callable[[Any], T]) -> Page[T]:
        return cls(nodes=[row(x) for x in raw["nodes"]], next=raw.get("next"))

    def __iter__(self) -> Iterator[T]:
        return iter(self.nodes)

    def __len__(self) -> int:
        return len(self.nodes)


#: Whom an anime is for.
#:
#: One of `G`, `PG`, `PG_13`, `R`, `R_PLUS`, `RX`.
#:
#: `G`: Everybody..
#:
#: `PG`: Children, with a parent..
#:
#: `PG_13`: 13 and older..
#:
#: `R`: 17 and older..
#:
#: `R_PLUS`: 17 and older, with nudity..
#:
#: `RX`: 18 and older..
AgeRating = str

#: Where an anime is in its run.
#:
#: One of `ANNOUNCED`, `ONGOING`, `RELEASED`.
AiringStatus = str

#: What kind of anime it is.
#:
#: One of `TV`, `MOVIE`, `OVA`, `ONA`, `SPECIAL`, `TV_SPECIAL`, `MUSIC`,
#: `OTHER`.
AnimeKind = str

#: The order of the catalogue.
#:
#: One of `POPULAR`, `SCORE`, `NEWEST`, `TRENDING`.
#:
#: `POPULAR`: The most watched first..
#:
#: `SCORE`: The best scored first..
#:
#: `NEWEST`: The newest first..
#:
#: `TRENDING`: What people are watching now..
AnimeSort = str

#: What kind of file it is.
#:
#: One of `IMAGE`, `VIDEO`, `AUDIO`, `FILE`.
AttachmentKind = str

#: The language of a name or a text. What is missing in it comes in another.
#:
#: One of `EN`, `RU`, `UK`, `UZ`, `JA`.
Lang = str

#: The order of a list.
#:
#: One of `ARRANGED`, `NEWEST`, `OLDEST`, `SCORE`.
#:
#: `ARRANGED`: The way its owner arranged it..
#:
#: `NEWEST`: The latest added first..
#:
#: `OLDEST`: The first added first..
#:
#: `SCORE`: The best scored first..
ListSort = str

#: What an anime is under on somebody's list.
#:
#: One of `PLANNED`, `WATCHING`, `PAUSED`, `DONE`, `DROPPED`.
WatchStatus = str


@dataclass(frozen=True, slots=True)
class Airing:
    """An episode on the schedule."""

    episode: int
    #: The day it airs, in UTC.
    date: str
    #: It has aired already.
    aired: bool
    #: It can be watched on Acyka already.
    available: bool
    #: The moment it airs. `null` when only the day is known.
    at: str | None = None
    anime: AnimeCard | None = None

    @classmethod
    def _parse(cls, raw: Any) -> Airing:
        return cls(
            episode=raw["episode"],
            date=raw["date"],
            aired=raw["aired"],
            available=raw["available"],
            at=raw.get("at"),
            anime=AnimeCard._parse(raw["anime"]) if raw.get("anime") else None,
        )


@dataclass(frozen=True, slots=True)
class Anime:
    """Everything about one anime that is not a list of its own."""

    id: str
    #: Its number on Shikimori, and in its address on acyka.cc.
    shikimori_id: int
    #: Its page on acyka.cc.
    url: str
    #: The name to show, in the language you ask for.
    name: str
    kind: AnimeKind
    #: It is for adults only. People who have not switched 18+ on never get these.
    adult: bool
    score: Score
    #: Every name it has.
    names: AnimeNames
    genres: list[str]
    studios: list[str]
    screenshots: list[str]
    #: The other name, to show under the first. Never the same text twice.
    original_name: str | None = None
    poster: str | None = None
    status: AiringStatus | None = None
    #: The year it began.
    year: int | None = None
    #: How many episodes it has. `null` when nobody knows yet.
    episodes: int | None = None
    description: str | None = None
    aired_from: str | None = None
    aired_to: str | None = None
    #: How long one episode is, in minutes.
    episode_minutes: int | None = None
    age_rating: AgeRating | None = None

    @classmethod
    def _parse(cls, raw: Any) -> Anime:
        return cls(
            id=raw["id"],
            shikimori_id=raw["shikimoriId"],
            url=raw["url"],
            name=raw["name"],
            kind=raw["kind"],
            adult=raw["adult"],
            score=Score._parse(raw["score"]),
            names=AnimeNames._parse(raw["names"]),
            genres=raw["genres"],
            studios=raw["studios"],
            screenshots=raw["screenshots"],
            original_name=raw.get("originalName"),
            poster=raw.get("poster"),
            status=raw.get("status"),
            year=raw.get("year"),
            episodes=raw.get("episodes"),
            description=raw.get("description"),
            aired_from=raw.get("airedFrom"),
            aired_to=raw.get("airedTo"),
            episode_minutes=raw.get("episodeMinutes"),
            age_rating=raw.get("ageRating"),
        )


@dataclass(frozen=True, slots=True)
class AnimeCard:
    """An anime as a list shows it."""

    id: str
    #: Its number on Shikimori, and in its address on acyka.cc.
    shikimori_id: int
    #: Its page on acyka.cc.
    url: str
    #: The name to show, in the language you ask for.
    name: str
    kind: AnimeKind
    #: It is for adults only. People who have not switched 18+ on never get these.
    adult: bool
    score: Score
    #: The other name, to show under the first. Never the same text twice.
    original_name: str | None = None
    poster: str | None = None
    status: AiringStatus | None = None
    #: The year it began.
    year: int | None = None
    #: How many episodes it has. `null` when nobody knows yet.
    episodes: int | None = None

    @classmethod
    def _parse(cls, raw: Any) -> AnimeCard:
        return cls(
            id=raw["id"],
            shikimori_id=raw["shikimoriId"],
            url=raw["url"],
            name=raw["name"],
            kind=raw["kind"],
            adult=raw["adult"],
            score=Score._parse(raw["score"]),
            original_name=raw.get("originalName"),
            poster=raw.get("poster"),
            status=raw.get("status"),
            year=raw.get("year"),
            episodes=raw.get("episodes"),
        )


@dataclass(frozen=True, slots=True)
class AnimeList:
    """A list of anime, with an owner and sometimes with members."""

    id: str
    #: The last part of its address.
    code: str
    #: Its page on acyka.cc.
    url: str
    #: `#RRGGBB`.
    color: str
    #: The three newest posters.
    posters: list[str]
    public: bool
    #: How many anime are in it.
    size: int
    about: str
    created_at: str
    updated_at: str
    #: How many people keep it saved.
    saves: int
    #: The eight genres most of it is, by the English names `genres` gives.
    genres: list[str]
    comment_count: int
    owner: UserCard
    #: What the reader may do here.
    rights: ListRights
    #: Its named parts, in order.
    groups: list[ListGroup]
    #: `null` when nobody has named it: show it as its status.
    name: str | None = None
    #: The status everything in it has. `null` for a list that is not about one.
    status: WatchStatus | None = None
    cover: str | None = None

    @classmethod
    def _parse(cls, raw: Any) -> AnimeList:
        return cls(
            id=raw["id"],
            code=raw["code"],
            url=raw["url"],
            color=raw["color"],
            posters=raw["posters"],
            public=raw["public"],
            size=raw["size"],
            about=raw["about"],
            created_at=raw["createdAt"],
            updated_at=raw["updatedAt"],
            saves=raw["saves"],
            genres=raw["genres"],
            comment_count=raw["commentCount"],
            owner=UserCard._parse(raw["owner"]),
            rights=ListRights._parse(raw["rights"]),
            groups=[ListGroup._parse(x) for x in raw["groups"]],
            name=raw.get("name"),
            status=raw.get("status"),
            cover=raw.get("cover"),
        )


@dataclass(frozen=True, slots=True)
class AnimeListCard:
    """A list as a page of lists shows it."""

    id: str
    #: The last part of its address.
    code: str
    #: Its page on acyka.cc.
    url: str
    #: `#RRGGBB`.
    color: str
    #: The three newest posters.
    posters: list[str]
    public: bool
    #: How many anime are in it.
    size: int
    #: `null` when nobody has named it: show it as its status.
    name: str | None = None
    #: The status everything in it has. `null` for a list that is not about one.
    status: WatchStatus | None = None
    cover: str | None = None

    @classmethod
    def _parse(cls, raw: Any) -> AnimeListCard:
        return cls(
            id=raw["id"],
            code=raw["code"],
            url=raw["url"],
            color=raw["color"],
            posters=raw["posters"],
            public=raw["public"],
            size=raw["size"],
            name=raw.get("name"),
            status=raw.get("status"),
            cover=raw.get("cover"),
        )


@dataclass(frozen=True, slots=True)
class AnimeNames:
    """Every name an anime has."""

    synonyms: list[str]
    english: str | None = None
    romaji: str | None = None
    native: str | None = None
    russian: str | None = None

    @classmethod
    def _parse(cls, raw: Any) -> AnimeNames:
        return cls(
            synonyms=raw["synonyms"],
            english=raw.get("english"),
            romaji=raw.get("romaji"),
            native=raw.get("native"),
            russian=raw.get("russian"),
        )


@dataclass(frozen=True, slots=True)
class AnimeRated:
    """Somebody scored an anime, or took the score back. The `data` of
    `anime.rated`.
    """

    #: The person's `id`, not their nickname.
    user_id: str
    #: The anime's `id`, as an answer gave it.
    anime_id: str
    #: Its number on Shikimori.
    shikimori_id: int
    #: From 1 to 10. `null` when it was taken back.
    score: int | None = None

    @classmethod
    def _parse(cls, raw: Any) -> AnimeRated:
        return cls(
            user_id=raw["userId"],
            anime_id=raw["animeId"],
            shikimori_id=raw["shikimoriId"],
            score=raw.get("score"),
        )


@dataclass(frozen=True, slots=True)
class Appearance:
    """An anime somebody is in or worked on."""

    #: What they were there: Main, Supporting, Director.
    roles: list[str]
    anime: AnimeCard

    @classmethod
    def _parse(cls, raw: Any) -> Appearance:
        return cls(
            roles=raw["roles"],
            anime=AnimeCard._parse(raw["anime"]),
        )


@dataclass(frozen=True, slots=True)
class Attachment:
    """A file sent with a post."""

    url: str
    #: Its size in bytes.
    bytes: int
    mime: str
    #: `null` for a kind this schema has no word for.
    kind: AttachmentKind | None = None
    #: The name it was sent under.
    name: str | None = None
    #: In pixels. `null` for what is not a picture or a video.
    width: int | None = None
    height: int | None = None
    #: How long it plays, in milliseconds.
    duration_ms: int | None = None

    @classmethod
    def _parse(cls, raw: Any) -> Attachment:
        return cls(
            url=raw["url"],
            bytes=raw["bytes"],
            mime=raw["mime"],
            kind=raw.get("kind"),
            name=raw.get("name"),
            width=raw.get("width"),
            height=raw.get("height"),
            duration_ms=raw.get("durationMs"),
        )


@dataclass(frozen=True, slots=True)
class Character:
    """Somebody in an anime."""

    id: str
    shikimori_id: int
    #: Their page on acyka.cc.
    url: str
    name: str
    #: How many anime they are in.
    anime_count: int
    #: Everybody who voiced them, the Japanese voice first.
    voices: list[Voice]
    original_name: str | None = None
    poster: str | None = None

    @classmethod
    def _parse(cls, raw: Any) -> Character:
        return cls(
            id=raw["id"],
            shikimori_id=raw["shikimoriId"],
            url=raw["url"],
            name=raw["name"],
            anime_count=raw["animeCount"],
            voices=[Voice._parse(x) for x in raw["voices"]],
            original_name=raw.get("originalName"),
            poster=raw.get("poster"),
        )


@dataclass(frozen=True, slots=True)
class CharacterCard:
    """A character as a list shows them."""

    id: str
    shikimori_id: int
    #: Their page on acyka.cc.
    url: str
    name: str
    original_name: str | None = None
    poster: str | None = None

    @classmethod
    def _parse(cls, raw: Any) -> CharacterCard:
        return cls(
            id=raw["id"],
            shikimori_id=raw["shikimoriId"],
            url=raw["url"],
            name=raw["name"],
            original_name=raw.get("originalName"),
            poster=raw.get("poster"),
        )


@dataclass(frozen=True, slots=True)
class CharacterCredit:
    """A character in one anime."""

    #: One of the main characters.
    main: bool
    roles: list[str]
    character: CharacterCard
    #: Who voiced them in this anime, the Japanese voice first.
    voices: list[Voice]

    @classmethod
    def _parse(cls, raw: Any) -> CharacterCredit:
        return cls(
            main=raw["main"],
            roles=raw["roles"],
            character=CharacterCard._parse(raw["character"]),
            voices=[Voice._parse(x) for x in raw["voices"]],
        )


@dataclass(frozen=True, slots=True)
class Entry:
    """What somebody has about one anime: a status, an episode, a score."""

    #: The last episode watched. 0 before the first.
    episode: int
    rewatching: bool
    updated_at: str
    anime: AnimeCard
    #: `null` when it is under no status and only watched or scored.
    status: WatchStatus | None = None
    #: From 1 to 10. `null` until they score it.
    score: int | None = None

    @classmethod
    def _parse(cls, raw: Any) -> Entry:
        return cls(
            episode=raw["episode"],
            rewatching=raw["rewatching"],
            updated_at=raw["updatedAt"],
            anime=AnimeCard._parse(raw["anime"]),
            status=raw.get("status"),
            score=raw.get("score"),
        )


@dataclass(frozen=True, slots=True)
class EpisodeAired:
    """An episode has aired and can be watched on Acyka. It is about the catalogue,
    so every application hears it. The `data` of `episode.aired`.
    """

    #: The anime's `id`, as an answer gave it.
    anime_id: str
    #: Its number on Shikimori.
    shikimori_id: int
    #: The last episode watched.
    episode: int

    @classmethod
    def _parse(cls, raw: Any) -> EpisodeAired:
        return cls(
            anime_id=raw["animeId"],
            shikimori_id=raw["shikimoriId"],
            episode=raw["episode"],
        )


@dataclass(frozen=True, slots=True)
class EpisodeFrames:
    """Frames from one episode."""

    episode: int
    frames: list[str]

    @classmethod
    def _parse(cls, raw: Any) -> EpisodeFrames:
        return cls(
            episode=raw["episode"],
            frames=raw["frames"],
        )


@dataclass(frozen=True, slots=True)
class FollowAdded:
    """Somebody started following somebody. The `data` of `follow.added`."""

    #: Who follows.
    user_id: str
    #: Whom they follow.
    followed_id: str

    @classmethod
    def _parse(cls, raw: Any) -> FollowAdded:
        return cls(
            user_id=raw["userId"],
            followed_id=raw["followedId"],
        )


@dataclass(frozen=True, slots=True)
class FollowRemoved:
    """Somebody stopped following somebody. The `data` of `follow.removed`."""

    #: Who followed.
    user_id: str
    #: Whom they followed.
    followed_id: str

    @classmethod
    def _parse(cls, raw: Any) -> FollowRemoved:
        return cls(
            user_id=raw["userId"],
            followed_id=raw["followedId"],
        )


@dataclass(frozen=True, slots=True)
class FranchiseEntry:
    """One anime of a franchise."""

    #: The one you asked about.
    current: bool
    anime: AnimeCard

    @classmethod
    def _parse(cls, raw: Any) -> FranchiseEntry:
        return cls(
            current=raw["current"],
            anime=AnimeCard._parse(raw["anime"]),
        )


@dataclass(frozen=True, slots=True)
class ListGroup:
    """A named part of a list."""

    id: str
    name: str
    position: int

    @classmethod
    def _parse(cls, raw: Any) -> ListGroup:
        return cls(
            id=raw["id"],
            name=raw["name"],
            position=raw["position"],
        )


@dataclass(frozen=True, slots=True)
class ListItem:
    """An anime in a list."""

    #: Its place in that part.
    position: int
    added_at: str
    anime: AnimeCard
    #: The part of the list it is in. `null` when it is in none.
    group_id: str | None = None
    note: str | None = None

    @classmethod
    def _parse(cls, raw: Any) -> ListItem:
        return cls(
            position=raw["position"],
            added_at=raw["addedAt"],
            anime=AnimeCard._parse(raw["anime"]),
            group_id=raw.get("groupId"),
            note=raw.get("note"),
        )


@dataclass(frozen=True, slots=True)
class ListItemAdded:
    """Somebody put an anime in a list of theirs. The `data` of `list.item_added`."""

    #: Whose list it is.
    user_id: str
    #: The `code` of the list.
    list_code: str
    #: The anime's `id`, as an answer gave it.
    anime_id: str
    #: Its number on Shikimori.
    shikimori_id: int
    #: The status the list is for. `null` for a list that is not about one.
    status: WatchStatus | None = None

    @classmethod
    def _parse(cls, raw: Any) -> ListItemAdded:
        return cls(
            user_id=raw["userId"],
            list_code=raw["listCode"],
            anime_id=raw["animeId"],
            shikimori_id=raw["shikimoriId"],
            status=raw.get("status"),
        )


@dataclass(frozen=True, slots=True)
class ListItemRemoved:
    """Somebody took an anime out of a list of theirs. The `data` of
    `list.item_removed`.
    """

    #: Whose list it is.
    user_id: str
    #: The `code` of the list.
    list_code: str
    #: The anime's `id`, as an answer gave it.
    anime_id: str
    #: Its number on Shikimori.
    shikimori_id: int
    #: The status the list is for. `null` for a list that is not about one.
    status: WatchStatus | None = None

    @classmethod
    def _parse(cls, raw: Any) -> ListItemRemoved:
        return cls(
            user_id=raw["userId"],
            list_code=raw["listCode"],
            anime_id=raw["animeId"],
            shikimori_id=raw["shikimoriId"],
            status=raw.get("status"),
        )


@dataclass(frozen=True, slots=True)
class ListRights:
    """What the reader may do to a list."""

    owner: bool
    member: bool
    add: bool
    remove: bool
    arrange: bool
    edit: bool

    @classmethod
    def _parse(cls, raw: Any) -> ListRights:
        return cls(
            owner=raw["owner"],
            member=raw["member"],
            add=raw["add"],
            remove=raw["remove"],
            arrange=raw["arrange"],
            edit=raw["edit"],
        )


@dataclass(frozen=True, slots=True)
class ListStats:
    """Somebody's lists in numbers."""

    planned: int
    watching: int
    rewatching: int
    paused: int
    done: int
    dropped: int
    #: Episodes watched.
    episodes: int
    #: Minutes watched.
    minutes: int
    #: How many anime they scored.
    rated: int
    #: The average of their scores. `null` when they gave none.
    average_score: float | None = None

    @classmethod
    def _parse(cls, raw: Any) -> ListStats:
        return cls(
            planned=raw["planned"],
            watching=raw["watching"],
            rewatching=raw["rewatching"],
            paused=raw["paused"],
            done=raw["done"],
            dropped=raw["dropped"],
            episodes=raw["episodes"],
            minutes=raw["minutes"],
            rated=raw["rated"],
            average_score=raw.get("averageScore"),
        )


@dataclass(frozen=True, slots=True)
class Person:
    """Somebody who made an anime or voiced a character."""

    id: str
    shikimori_id: int
    #: Their page on acyka.cc.
    url: str
    name: str
    voice_actor: bool
    mangaka: bool
    producer: bool
    #: How many anime they worked on.
    anime_count: int
    #: How many characters they voiced.
    role_count: int
    original_name: str | None = None
    poster: str | None = None
    #: Their name in Japanese script.
    native_name: str | None = None
    website: str | None = None

    @classmethod
    def _parse(cls, raw: Any) -> Person:
        return cls(
            id=raw["id"],
            shikimori_id=raw["shikimoriId"],
            url=raw["url"],
            name=raw["name"],
            voice_actor=raw["voiceActor"],
            mangaka=raw["mangaka"],
            producer=raw["producer"],
            anime_count=raw["animeCount"],
            role_count=raw["roleCount"],
            original_name=raw.get("originalName"),
            poster=raw.get("poster"),
            native_name=raw.get("nativeName"),
            website=raw.get("website"),
        )


@dataclass(frozen=True, slots=True)
class PersonCard:
    """Somebody as a list shows them."""

    id: str
    shikimori_id: int
    #: Their page on acyka.cc.
    url: str
    name: str
    original_name: str | None = None
    poster: str | None = None

    @classmethod
    def _parse(cls, raw: Any) -> PersonCard:
        return cls(
            id=raw["id"],
            shikimori_id=raw["shikimoriId"],
            url=raw["url"],
            name=raw["name"],
            original_name=raw.get("originalName"),
            poster=raw.get("poster"),
        )


@dataclass(frozen=True, slots=True)
class Post:
    """Something somebody wrote: on their timeline, about an anime, or under
    another post.
    """

    id: str
    #: What is between two `||` is a spoiler: show it when it is asked for.
    text: str
    created_at: str
    likes: int
    #: Votes up less votes down.
    score: int
    #: How many answers it has.
    replies: int
    author: UserCard
    #: Pictures, video and sound sent with it.
    attachments: list[Attachment]
    #: The episode it is about.
    episode: int | None = None
    #: The post it answers.
    reply_to: str | None = None
    #: The anime it is about.
    anime: AnimeCard | None = None

    @classmethod
    def _parse(cls, raw: Any) -> Post:
        return cls(
            id=raw["id"],
            text=raw["text"],
            created_at=raw["createdAt"],
            likes=raw["likes"],
            score=raw["score"],
            replies=raw["replies"],
            author=UserCard._parse(raw["author"]),
            attachments=[Attachment._parse(x) for x in raw["attachments"]],
            episode=raw.get("episode"),
            reply_to=raw.get("replyTo"),
            anime=AnimeCard._parse(raw["anime"]) if raw.get("anime") else None,
        )


@dataclass(frozen=True, slots=True)
class PostCreated:
    """Somebody wrote a post. The `data` of `post.created`."""

    #: The person's `id`, not their nickname.
    user_id: str
    #: The post's `id`.
    post_id: str
    #: What to look for.
    text: str
    #: The anime it is about.
    anime_id: str | None = None
    #: The episode it is about.
    episode: int | None = None
    #: The post it answers.
    reply_to: str | None = None

    @classmethod
    def _parse(cls, raw: Any) -> PostCreated:
        return cls(
            user_id=raw["userId"],
            post_id=raw["postId"],
            text=raw["text"],
            anime_id=raw.get("animeId"),
            episode=raw.get("episode"),
            reply_to=raw.get("replyTo"),
        )


@dataclass(frozen=True, slots=True)
class ProfileLink:
    """An address somebody put on their page."""

    #: Which site it is on: `github`, `telegram`, `site`.
    service: str
    #: Its address. Discord gives a page none, so there it is the name alone.
    address: str
    #: What they called it.
    label: str | None = None

    @classmethod
    def _parse(cls, raw: Any) -> ProfileLink:
        return cls(
            service=raw["service"],
            address=raw["address"],
            label=raw.get("label"),
        )


@dataclass(frozen=True, slots=True)
class Score:
    """What people think of an anime, out of ten."""

    #: How many scores were given on Acyka.
    votes: int
    #: The one number to show. `null` until there is something to count.
    value: float | None = None
    #: The average of the scores given on Acyka.
    acyka: float | None = None
    #: The score it has outside Acyka.
    outside: float | None = None

    @classmethod
    def _parse(cls, raw: Any) -> Score:
        return cls(
            votes=raw["votes"],
            value=raw.get("value"),
            acyka=raw.get("acyka"),
            outside=raw.get("outside"),
        )


@dataclass(frozen=True, slots=True)
class SearchResult:
    """What one text found."""

    text: str
    #: The most watched first.
    animes: list[AnimeCard]
    characters: list[CharacterCard]
    people: list[PersonCard]

    @classmethod
    def _parse(cls, raw: Any) -> SearchResult:
        return cls(
            text=raw["text"],
            animes=[AnimeCard._parse(x) for x in raw["animes"]],
            characters=[CharacterCard._parse(x) for x in raw["characters"]],
            people=[PersonCard._parse(x) for x in raw["people"]],
        )


@dataclass(frozen=True, slots=True)
class StaffCredit:
    """Somebody's work on one anime."""

    #: What they did: Director, Original Creator, Music.
    roles: list[str]
    person: PersonCard

    @classmethod
    def _parse(cls, raw: Any) -> StaffCredit:
        return cls(
            roles=raw["roles"],
            person=PersonCard._parse(raw["person"]),
        )


@dataclass(frozen=True, slots=True)
class User:
    """Somebody's profile. What they keep to themselves is `null`."""

    id: str
    nickname: str
    #: Their page on acyka.cc.
    url: str
    #: Acyka has checked that they are who they say they are.
    verified: bool
    #: Other names they go by.
    other_names: list[str]
    #: Where else they are, in their order.
    links: list[ProfileLink]
    avatar: str | None = None
    banner: str | None = None
    #: The line under their name.
    bio: str | None = None
    #: The longer text on their page.
    about: str | None = None
    joined_at: str | None = None
    follower_count: int | None = None
    following_count: int | None = None
    #: The signed-in person follows them. `null` when there is nobody signed in.
    followed_by_viewer: bool | None = None
    #: They follow the signed-in person. `null` when there is nobody signed in.
    follows_viewer: bool | None = None
    counts: UserCounts | None = None
    #: The anime at the top of their page.
    pinned: AnimeCard | None = None

    @classmethod
    def _parse(cls, raw: Any) -> User:
        return cls(
            id=raw["id"],
            nickname=raw["nickname"],
            url=raw["url"],
            verified=raw["verified"],
            other_names=raw["otherNames"],
            links=[ProfileLink._parse(x) for x in raw["links"]],
            avatar=raw.get("avatar"),
            banner=raw.get("banner"),
            bio=raw.get("bio"),
            about=raw.get("about"),
            joined_at=raw.get("joinedAt"),
            follower_count=raw.get("followerCount"),
            following_count=raw.get("followingCount"),
            followed_by_viewer=raw.get("followedByViewer"),
            follows_viewer=raw.get("followsViewer"),
            counts=UserCounts._parse(raw["counts"]) if raw.get("counts") else None,
            pinned=AnimeCard._parse(raw["pinned"]) if raw.get("pinned") else None,
        )


@dataclass(frozen=True, slots=True)
class UserCard:
    """Somebody with an account, as a list shows them."""

    id: str
    nickname: str
    #: Their page on acyka.cc.
    url: str
    #: Acyka has checked that they are who they say they are.
    verified: bool
    avatar: str | None = None

    @classmethod
    def _parse(cls, raw: Any) -> UserCard:
        return cls(
            id=raw["id"],
            nickname=raw["nickname"],
            url=raw["url"],
            verified=raw["verified"],
            avatar=raw.get("avatar"),
        )


@dataclass(frozen=True, slots=True)
class UserCounts:
    """How much somebody has on their lists."""

    animes: int
    #: Episodes they have marked as watched.
    episodes: int

    @classmethod
    def _parse(cls, raw: Any) -> UserCounts:
        return cls(
            animes=raw["animes"],
            episodes=raw["episodes"],
        )


@dataclass(frozen=True, slots=True)
class ViewerEmail:
    """The address of the person who signed in."""

    #: Where to write to them. `null` when they have none.
    email: str | None = None
    #: They have shown that the address is theirs.
    email_verified: bool | None = None

    @classmethod
    def _parse(cls, raw: Any) -> ViewerEmail:
        return cls(
            email=raw.get("email"),
            email_verified=raw.get("emailVerified"),
        )


@dataclass(frozen=True, slots=True)
class Voice:
    """Who speaks for a character, and in which language."""

    person: PersonCard
    #: A language tag: `ja` for the original. `null` when nobody has said.
    language: str | None = None

    @classmethod
    def _parse(cls, raw: Any) -> Voice:
        return cls(
            person=PersonCard._parse(raw["person"]),
            language=raw.get("language"),
        )


@dataclass(frozen=True, slots=True)
class VoicedRole:
    """A character somebody voiced, and the anime it was in."""

    character: CharacterCard
    anime: AnimeCard

    @classmethod
    def _parse(cls, raw: Any) -> VoicedRole:
        return cls(
            character=CharacterCard._parse(raw["character"]),
            anime=AnimeCard._parse(raw["anime"]),
        )


#: What each webhook carries in its ``data``, by the ``type`` it comes with.
EVENTS: dict[str, Any] = {
    "episode.aired": EpisodeAired,
    "list.item_added": ListItemAdded,
    "list.item_removed": ListItemRemoved,
    "anime.rated": AnimeRated,
    "post.created": PostCreated,
    "follow.added": FollowAdded,
    "follow.removed": FollowRemoved,
}

#: Every permission an application can be granted for this.
SCOPES: tuple[str, ...] = (
    "catalog:read",
    "email",
    "lists:read",
    "lists:write",
    "people:read",
    "profile",
    "social:read",
    "social:write",
)
