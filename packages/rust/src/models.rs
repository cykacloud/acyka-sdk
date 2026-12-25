//! Generated from the schema. Do not edit.

use serde::{Deserialize, Serialize};

/// One page of a list.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Page<T> {
    pub nodes: Vec<T>,
    /// Where the page after this one starts; `None` on the last.
    pub next: Option<String>,
}

impl<T> IntoIterator for Page<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        self.nodes.into_iter()
    }
}

/// Whom an anime is for.
///
/// One of `G`, `PG`, `PG_13`, `R`, `R_PLUS`, `RX`.
///
/// `G`: Everybody..
///
/// `PG`: Children, with a parent..
///
/// `PG_13`: 13 and older..
///
/// `R`: 17 and older..
///
/// `R_PLUS`: 17 and older, with nudity..
///
/// `RX`: 18 and older..
pub type AgeRating = String;

/// Where an anime is in its run.
///
/// One of `ANNOUNCED`, `ONGOING`, `RELEASED`.
pub type AiringStatus = String;

/// What kind of anime it is.
///
/// One of `TV`, `MOVIE`, `OVA`, `ONA`, `SPECIAL`, `TV_SPECIAL`, `MUSIC`,
/// `OTHER`.
pub type AnimeKind = String;

/// The order of the catalogue.
///
/// One of `POPULAR`, `SCORE`, `NEWEST`, `TRENDING`.
///
/// `POPULAR`: The most watched first..
///
/// `SCORE`: The best scored first..
///
/// `NEWEST`: The newest first..
///
/// `TRENDING`: What people are watching now..
pub type AnimeSort = String;

/// What kind of file it is.
///
/// One of `IMAGE`, `VIDEO`, `AUDIO`, `FILE`.
pub type AttachmentKind = String;

/// The language of a name or a text. What is missing in it comes in another.
///
/// One of `EN`, `RU`, `UK`, `UZ`, `JA`.
pub type Lang = String;

/// The order of a list.
///
/// One of `ARRANGED`, `NEWEST`, `OLDEST`, `SCORE`.
///
/// `ARRANGED`: The way its owner arranged it..
///
/// `NEWEST`: The latest added first..
///
/// `OLDEST`: The first added first..
///
/// `SCORE`: The best scored first..
pub type ListSort = String;

/// What an anime is under on somebody's list.
///
/// One of `PLANNED`, `WATCHING`, `PAUSED`, `DONE`, `DROPPED`.
pub type WatchStatus = String;

/// An episode on the schedule.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Airing {
    pub episode: i64,
    /// The day it airs, in UTC.
    pub date: String,
    /// The moment it airs. `null` when only the day is known.
    pub at: Option<String>,
    /// It has aired already.
    pub aired: bool,
    /// It can be watched on Acyka already.
    pub available: bool,
    pub anime: Option<AnimeCard>,
}

/// Everything about one anime that is not a list of its own.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Anime {
    pub id: String,
    /// Its number on Shikimori, and in its address on acyka.cc.
    #[serde(rename = "shikimoriId")]
    pub shikimori_id: i64,
    /// Its page on acyka.cc.
    pub url: String,
    /// The name to show, in the language you ask for.
    pub name: String,
    /// The other name, to show under the first. Never the same text twice.
    #[serde(rename = "originalName")]
    pub original_name: Option<String>,
    pub poster: Option<String>,
    pub kind: AnimeKind,
    pub status: Option<AiringStatus>,
    /// The year it began.
    pub year: Option<i64>,
    /// How many episodes it has. `null` when nobody knows yet.
    pub episodes: Option<i64>,
    /// It is for adults only. People who have not switched 18+ on never get these.
    pub adult: bool,
    pub score: Score,
    /// Every name it has.
    pub names: AnimeNames,
    pub description: Option<String>,
    #[serde(rename = "airedFrom")]
    pub aired_from: Option<String>,
    #[serde(rename = "airedTo")]
    pub aired_to: Option<String>,
    /// How long one episode is, in minutes.
    #[serde(rename = "episodeMinutes")]
    pub episode_minutes: Option<i64>,
    #[serde(rename = "ageRating")]
    pub age_rating: Option<AgeRating>,
    pub genres: Vec<String>,
    pub studios: Vec<String>,
    pub screenshots: Vec<String>,
}

/// An anime as a list shows it.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct AnimeCard {
    pub id: String,
    /// Its number on Shikimori, and in its address on acyka.cc.
    #[serde(rename = "shikimoriId")]
    pub shikimori_id: i64,
    /// Its page on acyka.cc.
    pub url: String,
    /// The name to show, in the language you ask for.
    pub name: String,
    /// The other name, to show under the first. Never the same text twice.
    #[serde(rename = "originalName")]
    pub original_name: Option<String>,
    pub poster: Option<String>,
    pub kind: AnimeKind,
    pub status: Option<AiringStatus>,
    /// The year it began.
    pub year: Option<i64>,
    /// How many episodes it has. `null` when nobody knows yet.
    pub episodes: Option<i64>,
    /// It is for adults only. People who have not switched 18+ on never get these.
    pub adult: bool,
    pub score: Score,
}

/// A list of anime, with an owner and sometimes with members.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct AnimeList {
    pub id: String,
    /// The last part of its address.
    pub code: String,
    /// Its page on acyka.cc.
    pub url: String,
    /// `null` when nobody has named it: show it as its status.
    pub name: Option<String>,
    /// The status everything in it has. `null` for a list that is not about one.
    pub status: Option<WatchStatus>,
    /// `#RRGGBB`.
    pub color: String,
    pub cover: Option<String>,
    /// The three newest posters.
    pub posters: Vec<String>,
    pub public: bool,
    /// How many anime are in it.
    pub size: i64,
    pub about: String,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
    /// How many people keep it saved.
    pub saves: i64,
    /// The eight genres most of it is, by the English names `genres` gives.
    pub genres: Vec<String>,
    #[serde(rename = "commentCount")]
    pub comment_count: i64,
    pub owner: UserCard,
    /// What the reader may do here.
    pub rights: ListRights,
    /// Its named parts, in order.
    pub groups: Vec<ListGroup>,
}

/// A list as a page of lists shows it.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct AnimeListCard {
    pub id: String,
    /// The last part of its address.
    pub code: String,
    /// Its page on acyka.cc.
    pub url: String,
    /// `null` when nobody has named it: show it as its status.
    pub name: Option<String>,
    /// The status everything in it has. `null` for a list that is not about one.
    pub status: Option<WatchStatus>,
    /// `#RRGGBB`.
    pub color: String,
    pub cover: Option<String>,
    /// The three newest posters.
    pub posters: Vec<String>,
    pub public: bool,
    /// How many anime are in it.
    pub size: i64,
}

/// Every name an anime has.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct AnimeNames {
    pub english: Option<String>,
    pub romaji: Option<String>,
    pub native: Option<String>,
    pub russian: Option<String>,
    pub synonyms: Vec<String>,
}

/// Somebody scored an anime, or took the score back. The `data` of
/// `anime.rated`.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct AnimeRated {
    /// The person's `id`, not their nickname.
    #[serde(rename = "userId")]
    pub user_id: String,
    /// The anime's `id`, as an answer gave it.
    #[serde(rename = "animeId")]
    pub anime_id: String,
    /// Its number on Shikimori.
    #[serde(rename = "shikimoriId")]
    pub shikimori_id: i64,
    /// From 1 to 10. `null` when it was taken back.
    pub score: Option<i64>,
}

/// An anime somebody is in or worked on.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Appearance {
    /// What they were there: Main, Supporting, Director.
    pub roles: Vec<String>,
    pub anime: AnimeCard,
}

/// A file sent with a post.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Attachment {
    /// `null` for a kind this schema has no word for.
    pub kind: Option<AttachmentKind>,
    pub url: String,
    /// The name it was sent under.
    pub name: Option<String>,
    /// Its size in bytes.
    pub bytes: i64,
    pub mime: String,
    /// In pixels. `null` for what is not a picture or a video.
    pub width: Option<i64>,
    pub height: Option<i64>,
    /// How long it plays, in milliseconds.
    #[serde(rename = "durationMs")]
    pub duration_ms: Option<i64>,
}

/// Somebody in an anime.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Character {
    pub id: String,
    #[serde(rename = "shikimoriId")]
    pub shikimori_id: i64,
    /// Their page on acyka.cc.
    pub url: String,
    pub name: String,
    #[serde(rename = "originalName")]
    pub original_name: Option<String>,
    pub poster: Option<String>,
    /// How many anime they are in.
    #[serde(rename = "animeCount")]
    pub anime_count: i64,
    /// Everybody who voiced them, the Japanese voice first.
    pub voices: Vec<Voice>,
}

/// A character as a list shows them.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct CharacterCard {
    pub id: String,
    #[serde(rename = "shikimoriId")]
    pub shikimori_id: i64,
    /// Their page on acyka.cc.
    pub url: String,
    pub name: String,
    #[serde(rename = "originalName")]
    pub original_name: Option<String>,
    pub poster: Option<String>,
}

/// A character in one anime.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct CharacterCredit {
    /// One of the main characters.
    pub main: bool,
    pub roles: Vec<String>,
    pub character: CharacterCard,
    /// Who voiced them in this anime, the Japanese voice first.
    pub voices: Vec<Voice>,
}

/// What somebody has about one anime: a status, an episode, a score.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Entry {
    /// `null` when it is under no status and only watched or scored.
    pub status: Option<WatchStatus>,
    /// The last episode watched. 0 before the first.
    pub episode: i64,
    /// From 1 to 10. `null` until they score it.
    pub score: Option<i64>,
    pub rewatching: bool,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
    pub anime: AnimeCard,
}

/// An episode has aired and can be watched on Acyka. It is about the catalogue,
/// so every application hears it. The `data` of `episode.aired`.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct EpisodeAired {
    /// The anime's `id`, as an answer gave it.
    #[serde(rename = "animeId")]
    pub anime_id: String,
    /// Its number on Shikimori.
    #[serde(rename = "shikimoriId")]
    pub shikimori_id: i64,
    /// The last episode watched.
    pub episode: i64,
}

/// Frames from one episode.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct EpisodeFrames {
    pub episode: i64,
    pub frames: Vec<String>,
}

/// Somebody started following somebody. The `data` of `follow.added`.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct FollowAdded {
    /// Who follows.
    #[serde(rename = "userId")]
    pub user_id: String,
    /// Whom they follow.
    #[serde(rename = "followedId")]
    pub followed_id: String,
}

/// Somebody stopped following somebody. The `data` of `follow.removed`.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct FollowRemoved {
    /// Who followed.
    #[serde(rename = "userId")]
    pub user_id: String,
    /// Whom they followed.
    #[serde(rename = "followedId")]
    pub followed_id: String,
}

/// One anime of a franchise.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct FranchiseEntry {
    /// The one you asked about.
    pub current: bool,
    pub anime: AnimeCard,
}

/// A named part of a list.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct ListGroup {
    pub id: String,
    pub name: String,
    pub position: i64,
}

/// An anime in a list.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct ListItem {
    /// Its place in that part.
    pub position: i64,
    /// The part of the list it is in. `null` when it is in none.
    #[serde(rename = "groupId")]
    pub group_id: Option<String>,
    pub note: Option<String>,
    #[serde(rename = "addedAt")]
    pub added_at: String,
    pub anime: AnimeCard,
}

/// Somebody put an anime in a list of theirs. The `data` of `list.item_added`.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct ListItemAdded {
    /// Whose list it is.
    #[serde(rename = "userId")]
    pub user_id: String,
    /// The `code` of the list.
    #[serde(rename = "listCode")]
    pub list_code: String,
    /// The status the list is for. `null` for a list that is not about one.
    pub status: Option<WatchStatus>,
    /// The anime's `id`, as an answer gave it.
    #[serde(rename = "animeId")]
    pub anime_id: String,
    /// Its number on Shikimori.
    #[serde(rename = "shikimoriId")]
    pub shikimori_id: i64,
}

/// Somebody took an anime out of a list of theirs. The `data` of
/// `list.item_removed`.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct ListItemRemoved {
    /// Whose list it is.
    #[serde(rename = "userId")]
    pub user_id: String,
    /// The `code` of the list.
    #[serde(rename = "listCode")]
    pub list_code: String,
    /// The status the list is for. `null` for a list that is not about one.
    pub status: Option<WatchStatus>,
    /// The anime's `id`, as an answer gave it.
    #[serde(rename = "animeId")]
    pub anime_id: String,
    /// Its number on Shikimori.
    #[serde(rename = "shikimoriId")]
    pub shikimori_id: i64,
}

/// What the reader may do to a list.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct ListRights {
    pub owner: bool,
    pub member: bool,
    pub add: bool,
    pub remove: bool,
    pub arrange: bool,
    pub edit: bool,
}

/// Somebody's lists in numbers.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct ListStats {
    pub planned: i64,
    pub watching: i64,
    pub rewatching: i64,
    pub paused: i64,
    pub done: i64,
    pub dropped: i64,
    /// Episodes watched.
    pub episodes: i64,
    /// Minutes watched.
    pub minutes: i64,
    /// How many anime they scored.
    pub rated: i64,
    /// The average of their scores. `null` when they gave none.
    #[serde(rename = "averageScore")]
    pub average_score: Option<f64>,
}

/// Somebody who made an anime or voiced a character.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Person {
    pub id: String,
    #[serde(rename = "shikimoriId")]
    pub shikimori_id: i64,
    /// Their page on acyka.cc.
    pub url: String,
    pub name: String,
    #[serde(rename = "originalName")]
    pub original_name: Option<String>,
    pub poster: Option<String>,
    /// Their name in Japanese script.
    #[serde(rename = "nativeName")]
    pub native_name: Option<String>,
    pub website: Option<String>,
    #[serde(rename = "voiceActor")]
    pub voice_actor: bool,
    pub mangaka: bool,
    pub producer: bool,
    /// How many anime they worked on.
    #[serde(rename = "animeCount")]
    pub anime_count: i64,
    /// How many characters they voiced.
    #[serde(rename = "roleCount")]
    pub role_count: i64,
}

/// Somebody as a list shows them.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct PersonCard {
    pub id: String,
    #[serde(rename = "shikimoriId")]
    pub shikimori_id: i64,
    /// Their page on acyka.cc.
    pub url: String,
    pub name: String,
    #[serde(rename = "originalName")]
    pub original_name: Option<String>,
    pub poster: Option<String>,
}

/// Something somebody wrote: on their timeline, about an anime, or under
/// another post.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Post {
    pub id: String,
    /// What is between two `||` is a spoiler: show it when it is asked for.
    pub text: String,
    /// The episode it is about.
    pub episode: Option<i64>,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    pub likes: i64,
    /// Votes up less votes down.
    pub score: i64,
    /// The post it answers.
    #[serde(rename = "replyTo")]
    pub reply_to: Option<String>,
    /// How many answers it has.
    pub replies: i64,
    pub author: UserCard,
    /// The anime it is about.
    pub anime: Option<AnimeCard>,
    /// Pictures, video and sound sent with it.
    pub attachments: Vec<Attachment>,
}

/// Somebody wrote a post. The `data` of `post.created`.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct PostCreated {
    /// The person's `id`, not their nickname.
    #[serde(rename = "userId")]
    pub user_id: String,
    /// The post's `id`.
    #[serde(rename = "postId")]
    pub post_id: String,
    /// What to look for.
    pub text: String,
    /// The anime it is about.
    #[serde(rename = "animeId")]
    pub anime_id: Option<String>,
    /// The episode it is about.
    pub episode: Option<i64>,
    /// The post it answers.
    #[serde(rename = "replyTo")]
    pub reply_to: Option<String>,
}

/// An address somebody put on their page.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct ProfileLink {
    /// Which site it is on: `github`, `telegram`, `site`.
    pub service: String,
    /// Its address. Discord gives a page none, so there it is the name alone.
    pub address: String,
    /// What they called it.
    pub label: Option<String>,
}

/// What people think of an anime, out of ten.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Score {
    /// The one number to show. `null` until there is something to count.
    pub value: Option<f64>,
    /// The average of the scores given on Acyka.
    pub acyka: Option<f64>,
    /// How many scores were given on Acyka.
    pub votes: i64,
    /// The score it has outside Acyka.
    pub outside: Option<f64>,
}

/// What one text found.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct SearchResult {
    pub text: String,
    /// The most watched first.
    pub animes: Vec<AnimeCard>,
    pub characters: Vec<CharacterCard>,
    pub people: Vec<PersonCard>,
}

/// Somebody's work on one anime.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct StaffCredit {
    /// What they did: Director, Original Creator, Music.
    pub roles: Vec<String>,
    pub person: PersonCard,
}

/// Somebody's profile. What they keep to themselves is `null`.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct User {
    pub id: String,
    pub nickname: String,
    /// Their page on acyka.cc.
    pub url: String,
    pub avatar: Option<String>,
    /// Acyka has checked that they are who they say they are.
    pub verified: bool,
    /// Other names they go by.
    #[serde(rename = "otherNames")]
    pub other_names: Vec<String>,
    pub banner: Option<String>,
    /// The line under their name.
    pub bio: Option<String>,
    /// The longer text on their page.
    pub about: Option<String>,
    #[serde(rename = "joinedAt")]
    pub joined_at: Option<String>,
    #[serde(rename = "followerCount")]
    pub follower_count: Option<i64>,
    #[serde(rename = "followingCount")]
    pub following_count: Option<i64>,
    /// The signed-in person follows them. `null` when there is nobody signed in.
    #[serde(rename = "followedByViewer")]
    pub followed_by_viewer: Option<bool>,
    /// They follow the signed-in person. `null` when there is nobody signed in.
    #[serde(rename = "followsViewer")]
    pub follows_viewer: Option<bool>,
    pub counts: Option<UserCounts>,
    /// The anime at the top of their page.
    pub pinned: Option<AnimeCard>,
    /// Where else they are, in their order.
    pub links: Vec<ProfileLink>,
}

/// Somebody with an account, as a list shows them.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct UserCard {
    pub id: String,
    pub nickname: String,
    /// Their page on acyka.cc.
    pub url: String,
    pub avatar: Option<String>,
    /// Acyka has checked that they are who they say they are.
    pub verified: bool,
}

/// How much somebody has on their lists.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct UserCounts {
    pub animes: i64,
    /// Episodes they have marked as watched.
    pub episodes: i64,
}

/// The address of the person who signed in.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct ViewerEmail {
    /// Where to write to them. `null` when they have none.
    pub email: Option<String>,
    /// They have shown that the address is theirs.
    #[serde(rename = "emailVerified")]
    pub email_verified: Option<bool>,
}

/// Who speaks for a character, and in which language.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Voice {
    /// A language tag: `ja` for the original. `null` when nobody has said.
    pub language: Option<String>,
    pub person: PersonCard,
}

/// A character somebody voiced, and the anime it was in.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct VoicedRole {
    pub character: CharacterCard,
    pub anime: AnimeCard,
}

/// What happened, out of a webhook.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Event {
    /// `episode.aired`: An episode has aired and can be watched on Acyka. It is
    /// about the catalogue, so every application hears it.
    EpisodeAired(EpisodeAired),
    /// `list.item_added`: Somebody put an anime in a list of theirs.
    ListItemAdded(ListItemAdded),
    /// `list.item_removed`: Somebody took an anime out of a list of theirs.
    ListItemRemoved(ListItemRemoved),
    /// `anime.rated`: Somebody scored an anime, or took the score back.
    AnimeRated(AnimeRated),
    /// `post.created`: Somebody wrote a post.
    PostCreated(PostCreated),
    /// `follow.added`: Somebody started following somebody.
    FollowAdded(FollowAdded),
    /// `follow.removed`: Somebody stopped following somebody.
    FollowRemoved(FollowRemoved),
    /// Something this version has never heard of, as it came.
    Unknown {
        kind: String,
        data: serde_json::Value,
    },
}

impl Event {
    pub(crate) fn read(kind: &str, data: serde_json::Value) -> serde_json::Result<Self> {
        Ok(match kind {
            "episode.aired" => Self::EpisodeAired(serde_json::from_value(data)?),
            "list.item_added" => Self::ListItemAdded(serde_json::from_value(data)?),
            "list.item_removed" => Self::ListItemRemoved(serde_json::from_value(data)?),
            "anime.rated" => Self::AnimeRated(serde_json::from_value(data)?),
            "post.created" => Self::PostCreated(serde_json::from_value(data)?),
            "follow.added" => Self::FollowAdded(serde_json::from_value(data)?),
            "follow.removed" => Self::FollowRemoved(serde_json::from_value(data)?),
            _ => Self::Unknown {
                kind: kind.to_owned(),
                data,
            },
        })
    }

    /// Its name on the wire: `episode.aired` and the rest.
    pub fn kind(&self) -> &str {
        match self {
            Self::EpisodeAired(_) => "episode.aired",
            Self::ListItemAdded(_) => "list.item_added",
            Self::ListItemRemoved(_) => "list.item_removed",
            Self::AnimeRated(_) => "anime.rated",
            Self::PostCreated(_) => "post.created",
            Self::FollowAdded(_) => "follow.added",
            Self::FollowRemoved(_) => "follow.removed",
            Self::Unknown { kind, .. } => kind,
        }
    }
}

/// Every permission an application can be granted for this.
pub const SCOPES: &[&str] = &[
    "catalog:read",
    "email",
    "lists:read",
    "lists:write",
    "people:read",
    "profile",
    "social:read",
    "social:write",
];
