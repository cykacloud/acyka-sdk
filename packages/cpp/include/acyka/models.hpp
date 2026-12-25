// Generated from the schema. Do not edit.
#pragma once

#include <cstdint>
#include <optional>
#include <string>
#include <variant>
#include <vector>

#include <nlohmann/json.hpp>

namespace acyka {

/// One page of a list.
template <typename T>
struct page {
    std::vector<T> nodes;
    /// where the page after this one starts; empty on the last
    std::optional<std::string> next;

    auto begin() const { return nodes.begin(); }
    auto end() const { return nodes.end(); }
};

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
using AgeRating = std::string;

/// Where an anime is in its run.
///
/// One of `ANNOUNCED`, `ONGOING`, `RELEASED`.
using AiringStatus = std::string;

/// What kind of anime it is.
///
/// One of `TV`, `MOVIE`, `OVA`, `ONA`, `SPECIAL`, `TV_SPECIAL`, `MUSIC`,
/// `OTHER`.
using AnimeKind = std::string;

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
using AnimeSort = std::string;

/// What kind of file it is.
///
/// One of `IMAGE`, `VIDEO`, `AUDIO`, `FILE`.
using AttachmentKind = std::string;

/// The language of a name or a text. What is missing in it comes in another.
///
/// One of `EN`, `RU`, `UK`, `UZ`, `JA`.
using Lang = std::string;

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
using ListSort = std::string;

/// What an anime is under on somebody's list.
///
/// One of `PLANNED`, `WATCHING`, `PAUSED`, `DONE`, `DROPPED`.
using WatchStatus = std::string;

namespace detail {

/// One optional field, left empty when it is null or is not there.
template <typename T>
inline void read(const nlohmann::json& raw, const char* key, std::optional<T>& out) {
    const auto found = raw.find(key);
    out = found == raw.end() || found->is_null() ? std::nullopt : std::optional<T>(found->template get<T>());
}

}  // namespace detail

template <typename T>
void from_json(const nlohmann::json& raw, page<T>& out) {
    raw.at("nodes").get_to(out.nodes);
    detail::read(raw, "next", out.next);
}

/// What people think of an anime, out of ten.
struct Score {
    /// The one number to show. `null` until there is something to count.
    std::optional<double> value;
    /// The average of the scores given on Acyka.
    std::optional<double> acyka;
    /// How many scores were given on Acyka.
    std::int64_t votes{};
    /// The score it has outside Acyka.
    std::optional<double> outside;
};

inline void from_json(const nlohmann::json& raw, Score& out) {
    detail::read(raw, "value", out.value);
    detail::read(raw, "acyka", out.acyka);
    raw.at("votes").get_to(out.votes);
    detail::read(raw, "outside", out.outside);
}

/// An anime as a list shows it.
struct AnimeCard {
    std::string id{};
    /// Its number on Shikimori, and in its address on acyka.cc.
    std::int64_t shikimori_id{};
    /// Its page on acyka.cc.
    std::string url{};
    /// The name to show, in the language you ask for.
    std::string name{};
    /// The other name, to show under the first. Never the same text twice.
    std::optional<std::string> original_name;
    std::optional<std::string> poster;
    AnimeKind kind{};
    std::optional<AiringStatus> status;
    /// The year it began.
    std::optional<std::int64_t> year;
    /// How many episodes it has. `null` when nobody knows yet.
    std::optional<std::int64_t> episodes;
    /// It is for adults only. People who have not switched 18+ on never get these.
    bool adult{};
    Score score{};
};

inline void from_json(const nlohmann::json& raw, AnimeCard& out) {
    raw.at("id").get_to(out.id);
    raw.at("shikimoriId").get_to(out.shikimori_id);
    raw.at("url").get_to(out.url);
    raw.at("name").get_to(out.name);
    detail::read(raw, "originalName", out.original_name);
    detail::read(raw, "poster", out.poster);
    raw.at("kind").get_to(out.kind);
    detail::read(raw, "status", out.status);
    detail::read(raw, "year", out.year);
    detail::read(raw, "episodes", out.episodes);
    raw.at("adult").get_to(out.adult);
    raw.at("score").get_to(out.score);
}

/// An episode on the schedule.
struct Airing {
    std::int64_t episode{};
    /// The day it airs, in UTC.
    std::string date{};
    /// The moment it airs. `null` when only the day is known.
    std::optional<std::string> at;
    /// It has aired already.
    bool aired{};
    /// It can be watched on Acyka already.
    bool available{};
    std::optional<AnimeCard> anime;
};

inline void from_json(const nlohmann::json& raw, Airing& out) {
    raw.at("episode").get_to(out.episode);
    raw.at("date").get_to(out.date);
    detail::read(raw, "at", out.at);
    raw.at("aired").get_to(out.aired);
    raw.at("available").get_to(out.available);
    detail::read(raw, "anime", out.anime);
}

/// Every name an anime has.
struct AnimeNames {
    std::optional<std::string> english;
    std::optional<std::string> romaji;
    std::optional<std::string> native;
    std::optional<std::string> russian;
    std::vector<std::string> synonyms{};
};

inline void from_json(const nlohmann::json& raw, AnimeNames& out) {
    detail::read(raw, "english", out.english);
    detail::read(raw, "romaji", out.romaji);
    detail::read(raw, "native", out.native);
    detail::read(raw, "russian", out.russian);
    raw.at("synonyms").get_to(out.synonyms);
}

/// Everything about one anime that is not a list of its own.
struct Anime {
    std::string id{};
    /// Its number on Shikimori, and in its address on acyka.cc.
    std::int64_t shikimori_id{};
    /// Its page on acyka.cc.
    std::string url{};
    /// The name to show, in the language you ask for.
    std::string name{};
    /// The other name, to show under the first. Never the same text twice.
    std::optional<std::string> original_name;
    std::optional<std::string> poster;
    AnimeKind kind{};
    std::optional<AiringStatus> status;
    /// The year it began.
    std::optional<std::int64_t> year;
    /// How many episodes it has. `null` when nobody knows yet.
    std::optional<std::int64_t> episodes;
    /// It is for adults only. People who have not switched 18+ on never get these.
    bool adult{};
    Score score{};
    /// Every name it has.
    AnimeNames names{};
    std::optional<std::string> description;
    std::optional<std::string> aired_from;
    std::optional<std::string> aired_to;
    /// How long one episode is, in minutes.
    std::optional<std::int64_t> episode_minutes;
    std::optional<AgeRating> age_rating;
    std::vector<std::string> genres{};
    std::vector<std::string> studios{};
    std::vector<std::string> screenshots{};
};

inline void from_json(const nlohmann::json& raw, Anime& out) {
    raw.at("id").get_to(out.id);
    raw.at("shikimoriId").get_to(out.shikimori_id);
    raw.at("url").get_to(out.url);
    raw.at("name").get_to(out.name);
    detail::read(raw, "originalName", out.original_name);
    detail::read(raw, "poster", out.poster);
    raw.at("kind").get_to(out.kind);
    detail::read(raw, "status", out.status);
    detail::read(raw, "year", out.year);
    detail::read(raw, "episodes", out.episodes);
    raw.at("adult").get_to(out.adult);
    raw.at("score").get_to(out.score);
    raw.at("names").get_to(out.names);
    detail::read(raw, "description", out.description);
    detail::read(raw, "airedFrom", out.aired_from);
    detail::read(raw, "airedTo", out.aired_to);
    detail::read(raw, "episodeMinutes", out.episode_minutes);
    detail::read(raw, "ageRating", out.age_rating);
    raw.at("genres").get_to(out.genres);
    raw.at("studios").get_to(out.studios);
    raw.at("screenshots").get_to(out.screenshots);
}

/// Somebody with an account, as a list shows them.
struct UserCard {
    std::string id{};
    std::string nickname{};
    /// Their page on acyka.cc.
    std::string url{};
    std::optional<std::string> avatar;
    /// Acyka has checked that they are who they say they are.
    bool verified{};
};

inline void from_json(const nlohmann::json& raw, UserCard& out) {
    raw.at("id").get_to(out.id);
    raw.at("nickname").get_to(out.nickname);
    raw.at("url").get_to(out.url);
    detail::read(raw, "avatar", out.avatar);
    raw.at("verified").get_to(out.verified);
}

/// What the reader may do to a list.
struct ListRights {
    bool owner{};
    bool member{};
    bool add{};
    bool remove{};
    bool arrange{};
    bool edit{};
};

inline void from_json(const nlohmann::json& raw, ListRights& out) {
    raw.at("owner").get_to(out.owner);
    raw.at("member").get_to(out.member);
    raw.at("add").get_to(out.add);
    raw.at("remove").get_to(out.remove);
    raw.at("arrange").get_to(out.arrange);
    raw.at("edit").get_to(out.edit);
}

/// A named part of a list.
struct ListGroup {
    std::string id{};
    std::string name{};
    std::int64_t position{};
};

inline void from_json(const nlohmann::json& raw, ListGroup& out) {
    raw.at("id").get_to(out.id);
    raw.at("name").get_to(out.name);
    raw.at("position").get_to(out.position);
}

/// A list of anime, with an owner and sometimes with members.
struct AnimeList {
    std::string id{};
    /// The last part of its address.
    std::string code{};
    /// Its page on acyka.cc.
    std::string url{};
    /// `null` when nobody has named it: show it as its status.
    std::optional<std::string> name;
    /// The status everything in it has. `null` for a list that is not about one.
    std::optional<WatchStatus> status;
    /// `#RRGGBB`.
    std::string color{};
    std::optional<std::string> cover;
    /// The three newest posters.
    std::vector<std::string> posters{};
    bool public_{};
    /// How many anime are in it.
    std::int64_t size{};
    std::string about{};
    std::string created_at{};
    std::string updated_at{};
    /// How many people keep it saved.
    std::int64_t saves{};
    /// The eight genres most of it is, by the English names `genres` gives.
    std::vector<std::string> genres{};
    std::int64_t comment_count{};
    UserCard owner{};
    /// What the reader may do here.
    ListRights rights{};
    /// Its named parts, in order.
    std::vector<ListGroup> groups{};
};

inline void from_json(const nlohmann::json& raw, AnimeList& out) {
    raw.at("id").get_to(out.id);
    raw.at("code").get_to(out.code);
    raw.at("url").get_to(out.url);
    detail::read(raw, "name", out.name);
    detail::read(raw, "status", out.status);
    raw.at("color").get_to(out.color);
    detail::read(raw, "cover", out.cover);
    raw.at("posters").get_to(out.posters);
    raw.at("public").get_to(out.public_);
    raw.at("size").get_to(out.size);
    raw.at("about").get_to(out.about);
    raw.at("createdAt").get_to(out.created_at);
    raw.at("updatedAt").get_to(out.updated_at);
    raw.at("saves").get_to(out.saves);
    raw.at("genres").get_to(out.genres);
    raw.at("commentCount").get_to(out.comment_count);
    raw.at("owner").get_to(out.owner);
    raw.at("rights").get_to(out.rights);
    raw.at("groups").get_to(out.groups);
}

/// A list as a page of lists shows it.
struct AnimeListCard {
    std::string id{};
    /// The last part of its address.
    std::string code{};
    /// Its page on acyka.cc.
    std::string url{};
    /// `null` when nobody has named it: show it as its status.
    std::optional<std::string> name;
    /// The status everything in it has. `null` for a list that is not about one.
    std::optional<WatchStatus> status;
    /// `#RRGGBB`.
    std::string color{};
    std::optional<std::string> cover;
    /// The three newest posters.
    std::vector<std::string> posters{};
    bool public_{};
    /// How many anime are in it.
    std::int64_t size{};
};

inline void from_json(const nlohmann::json& raw, AnimeListCard& out) {
    raw.at("id").get_to(out.id);
    raw.at("code").get_to(out.code);
    raw.at("url").get_to(out.url);
    detail::read(raw, "name", out.name);
    detail::read(raw, "status", out.status);
    raw.at("color").get_to(out.color);
    detail::read(raw, "cover", out.cover);
    raw.at("posters").get_to(out.posters);
    raw.at("public").get_to(out.public_);
    raw.at("size").get_to(out.size);
}

/// Somebody scored an anime, or took the score back. The `data` of
/// `anime.rated`.
struct AnimeRated {
    /// The person's `id`, not their nickname.
    std::string user_id{};
    /// The anime's `id`, as an answer gave it.
    std::string anime_id{};
    /// Its number on Shikimori.
    std::int64_t shikimori_id{};
    /// From 1 to 10. `null` when it was taken back.
    std::optional<std::int64_t> score;
};

inline void from_json(const nlohmann::json& raw, AnimeRated& out) {
    raw.at("userId").get_to(out.user_id);
    raw.at("animeId").get_to(out.anime_id);
    raw.at("shikimoriId").get_to(out.shikimori_id);
    detail::read(raw, "score", out.score);
}

/// An anime somebody is in or worked on.
struct Appearance {
    /// What they were there: Main, Supporting, Director.
    std::vector<std::string> roles{};
    AnimeCard anime{};
};

inline void from_json(const nlohmann::json& raw, Appearance& out) {
    raw.at("roles").get_to(out.roles);
    raw.at("anime").get_to(out.anime);
}

/// A file sent with a post.
struct Attachment {
    /// `null` for a kind this schema has no word for.
    std::optional<AttachmentKind> kind;
    std::string url{};
    /// The name it was sent under.
    std::optional<std::string> name;
    /// Its size in bytes.
    std::int64_t bytes{};
    std::string mime{};
    /// In pixels. `null` for what is not a picture or a video.
    std::optional<std::int64_t> width;
    std::optional<std::int64_t> height;
    /// How long it plays, in milliseconds.
    std::optional<std::int64_t> duration_ms;
};

inline void from_json(const nlohmann::json& raw, Attachment& out) {
    detail::read(raw, "kind", out.kind);
    raw.at("url").get_to(out.url);
    detail::read(raw, "name", out.name);
    raw.at("bytes").get_to(out.bytes);
    raw.at("mime").get_to(out.mime);
    detail::read(raw, "width", out.width);
    detail::read(raw, "height", out.height);
    detail::read(raw, "durationMs", out.duration_ms);
}

/// Somebody as a list shows them.
struct PersonCard {
    std::string id{};
    std::int64_t shikimori_id{};
    /// Their page on acyka.cc.
    std::string url{};
    std::string name{};
    std::optional<std::string> original_name;
    std::optional<std::string> poster;
};

inline void from_json(const nlohmann::json& raw, PersonCard& out) {
    raw.at("id").get_to(out.id);
    raw.at("shikimoriId").get_to(out.shikimori_id);
    raw.at("url").get_to(out.url);
    raw.at("name").get_to(out.name);
    detail::read(raw, "originalName", out.original_name);
    detail::read(raw, "poster", out.poster);
}

/// Who speaks for a character, and in which language.
struct Voice {
    /// A language tag: `ja` for the original. `null` when nobody has said.
    std::optional<std::string> language;
    PersonCard person{};
};

inline void from_json(const nlohmann::json& raw, Voice& out) {
    detail::read(raw, "language", out.language);
    raw.at("person").get_to(out.person);
}

/// Somebody in an anime.
struct Character {
    std::string id{};
    std::int64_t shikimori_id{};
    /// Their page on acyka.cc.
    std::string url{};
    std::string name{};
    std::optional<std::string> original_name;
    std::optional<std::string> poster;
    /// How many anime they are in.
    std::int64_t anime_count{};
    /// Everybody who voiced them, the Japanese voice first.
    std::vector<Voice> voices{};
};

inline void from_json(const nlohmann::json& raw, Character& out) {
    raw.at("id").get_to(out.id);
    raw.at("shikimoriId").get_to(out.shikimori_id);
    raw.at("url").get_to(out.url);
    raw.at("name").get_to(out.name);
    detail::read(raw, "originalName", out.original_name);
    detail::read(raw, "poster", out.poster);
    raw.at("animeCount").get_to(out.anime_count);
    raw.at("voices").get_to(out.voices);
}

/// A character as a list shows them.
struct CharacterCard {
    std::string id{};
    std::int64_t shikimori_id{};
    /// Their page on acyka.cc.
    std::string url{};
    std::string name{};
    std::optional<std::string> original_name;
    std::optional<std::string> poster;
};

inline void from_json(const nlohmann::json& raw, CharacterCard& out) {
    raw.at("id").get_to(out.id);
    raw.at("shikimoriId").get_to(out.shikimori_id);
    raw.at("url").get_to(out.url);
    raw.at("name").get_to(out.name);
    detail::read(raw, "originalName", out.original_name);
    detail::read(raw, "poster", out.poster);
}

/// A character in one anime.
struct CharacterCredit {
    /// One of the main characters.
    bool main{};
    std::vector<std::string> roles{};
    CharacterCard character{};
    /// Who voiced them in this anime, the Japanese voice first.
    std::vector<Voice> voices{};
};

inline void from_json(const nlohmann::json& raw, CharacterCredit& out) {
    raw.at("main").get_to(out.main);
    raw.at("roles").get_to(out.roles);
    raw.at("character").get_to(out.character);
    raw.at("voices").get_to(out.voices);
}

/// What somebody has about one anime: a status, an episode, a score.
struct Entry {
    /// `null` when it is under no status and only watched or scored.
    std::optional<WatchStatus> status;
    /// The last episode watched. 0 before the first.
    std::int64_t episode{};
    /// From 1 to 10. `null` until they score it.
    std::optional<std::int64_t> score;
    bool rewatching{};
    std::string updated_at{};
    AnimeCard anime{};
};

inline void from_json(const nlohmann::json& raw, Entry& out) {
    detail::read(raw, "status", out.status);
    raw.at("episode").get_to(out.episode);
    detail::read(raw, "score", out.score);
    raw.at("rewatching").get_to(out.rewatching);
    raw.at("updatedAt").get_to(out.updated_at);
    raw.at("anime").get_to(out.anime);
}

/// An episode has aired and can be watched on Acyka. It is about the catalogue,
/// so every application hears it. The `data` of `episode.aired`.
struct EpisodeAired {
    /// The anime's `id`, as an answer gave it.
    std::string anime_id{};
    /// Its number on Shikimori.
    std::int64_t shikimori_id{};
    /// The last episode watched.
    std::int64_t episode{};
};

inline void from_json(const nlohmann::json& raw, EpisodeAired& out) {
    raw.at("animeId").get_to(out.anime_id);
    raw.at("shikimoriId").get_to(out.shikimori_id);
    raw.at("episode").get_to(out.episode);
}

/// Frames from one episode.
struct EpisodeFrames {
    std::int64_t episode{};
    std::vector<std::string> frames{};
};

inline void from_json(const nlohmann::json& raw, EpisodeFrames& out) {
    raw.at("episode").get_to(out.episode);
    raw.at("frames").get_to(out.frames);
}

/// Somebody started following somebody. The `data` of `follow.added`.
struct FollowAdded {
    /// Who follows.
    std::string user_id{};
    /// Whom they follow.
    std::string followed_id{};
};

inline void from_json(const nlohmann::json& raw, FollowAdded& out) {
    raw.at("userId").get_to(out.user_id);
    raw.at("followedId").get_to(out.followed_id);
}

/// Somebody stopped following somebody. The `data` of `follow.removed`.
struct FollowRemoved {
    /// Who followed.
    std::string user_id{};
    /// Whom they followed.
    std::string followed_id{};
};

inline void from_json(const nlohmann::json& raw, FollowRemoved& out) {
    raw.at("userId").get_to(out.user_id);
    raw.at("followedId").get_to(out.followed_id);
}

/// One anime of a franchise.
struct FranchiseEntry {
    /// The one you asked about.
    bool current{};
    AnimeCard anime{};
};

inline void from_json(const nlohmann::json& raw, FranchiseEntry& out) {
    raw.at("current").get_to(out.current);
    raw.at("anime").get_to(out.anime);
}

/// An anime in a list.
struct ListItem {
    /// Its place in that part.
    std::int64_t position{};
    /// The part of the list it is in. `null` when it is in none.
    std::optional<std::string> group_id;
    std::optional<std::string> note;
    std::string added_at{};
    AnimeCard anime{};
};

inline void from_json(const nlohmann::json& raw, ListItem& out) {
    raw.at("position").get_to(out.position);
    detail::read(raw, "groupId", out.group_id);
    detail::read(raw, "note", out.note);
    raw.at("addedAt").get_to(out.added_at);
    raw.at("anime").get_to(out.anime);
}

/// Somebody put an anime in a list of theirs. The `data` of `list.item_added`.
struct ListItemAdded {
    /// Whose list it is.
    std::string user_id{};
    /// The `code` of the list.
    std::string list_code{};
    /// The status the list is for. `null` for a list that is not about one.
    std::optional<WatchStatus> status;
    /// The anime's `id`, as an answer gave it.
    std::string anime_id{};
    /// Its number on Shikimori.
    std::int64_t shikimori_id{};
};

inline void from_json(const nlohmann::json& raw, ListItemAdded& out) {
    raw.at("userId").get_to(out.user_id);
    raw.at("listCode").get_to(out.list_code);
    detail::read(raw, "status", out.status);
    raw.at("animeId").get_to(out.anime_id);
    raw.at("shikimoriId").get_to(out.shikimori_id);
}

/// Somebody took an anime out of a list of theirs. The `data` of
/// `list.item_removed`.
struct ListItemRemoved {
    /// Whose list it is.
    std::string user_id{};
    /// The `code` of the list.
    std::string list_code{};
    /// The status the list is for. `null` for a list that is not about one.
    std::optional<WatchStatus> status;
    /// The anime's `id`, as an answer gave it.
    std::string anime_id{};
    /// Its number on Shikimori.
    std::int64_t shikimori_id{};
};

inline void from_json(const nlohmann::json& raw, ListItemRemoved& out) {
    raw.at("userId").get_to(out.user_id);
    raw.at("listCode").get_to(out.list_code);
    detail::read(raw, "status", out.status);
    raw.at("animeId").get_to(out.anime_id);
    raw.at("shikimoriId").get_to(out.shikimori_id);
}

/// Somebody's lists in numbers.
struct ListStats {
    std::int64_t planned{};
    std::int64_t watching{};
    std::int64_t rewatching{};
    std::int64_t paused{};
    std::int64_t done{};
    std::int64_t dropped{};
    /// Episodes watched.
    std::int64_t episodes{};
    /// Minutes watched.
    std::int64_t minutes{};
    /// How many anime they scored.
    std::int64_t rated{};
    /// The average of their scores. `null` when they gave none.
    std::optional<double> average_score;
};

inline void from_json(const nlohmann::json& raw, ListStats& out) {
    raw.at("planned").get_to(out.planned);
    raw.at("watching").get_to(out.watching);
    raw.at("rewatching").get_to(out.rewatching);
    raw.at("paused").get_to(out.paused);
    raw.at("done").get_to(out.done);
    raw.at("dropped").get_to(out.dropped);
    raw.at("episodes").get_to(out.episodes);
    raw.at("minutes").get_to(out.minutes);
    raw.at("rated").get_to(out.rated);
    detail::read(raw, "averageScore", out.average_score);
}

/// Somebody who made an anime or voiced a character.
struct Person {
    std::string id{};
    std::int64_t shikimori_id{};
    /// Their page on acyka.cc.
    std::string url{};
    std::string name{};
    std::optional<std::string> original_name;
    std::optional<std::string> poster;
    /// Their name in Japanese script.
    std::optional<std::string> native_name;
    std::optional<std::string> website;
    bool voice_actor{};
    bool mangaka{};
    bool producer{};
    /// How many anime they worked on.
    std::int64_t anime_count{};
    /// How many characters they voiced.
    std::int64_t role_count{};
};

inline void from_json(const nlohmann::json& raw, Person& out) {
    raw.at("id").get_to(out.id);
    raw.at("shikimoriId").get_to(out.shikimori_id);
    raw.at("url").get_to(out.url);
    raw.at("name").get_to(out.name);
    detail::read(raw, "originalName", out.original_name);
    detail::read(raw, "poster", out.poster);
    detail::read(raw, "nativeName", out.native_name);
    detail::read(raw, "website", out.website);
    raw.at("voiceActor").get_to(out.voice_actor);
    raw.at("mangaka").get_to(out.mangaka);
    raw.at("producer").get_to(out.producer);
    raw.at("animeCount").get_to(out.anime_count);
    raw.at("roleCount").get_to(out.role_count);
}

/// Something somebody wrote: on their timeline, about an anime, or under
/// another post.
struct Post {
    std::string id{};
    /// What is between two `||` is a spoiler: show it when it is asked for.
    std::string text{};
    /// The episode it is about.
    std::optional<std::int64_t> episode;
    std::string created_at{};
    std::int64_t likes{};
    /// Votes up less votes down.
    std::int64_t score{};
    /// The post it answers.
    std::optional<std::string> reply_to;
    /// How many answers it has.
    std::int64_t replies{};
    UserCard author{};
    /// The anime it is about.
    std::optional<AnimeCard> anime;
    /// Pictures, video and sound sent with it.
    std::vector<Attachment> attachments{};
};

inline void from_json(const nlohmann::json& raw, Post& out) {
    raw.at("id").get_to(out.id);
    raw.at("text").get_to(out.text);
    detail::read(raw, "episode", out.episode);
    raw.at("createdAt").get_to(out.created_at);
    raw.at("likes").get_to(out.likes);
    raw.at("score").get_to(out.score);
    detail::read(raw, "replyTo", out.reply_to);
    raw.at("replies").get_to(out.replies);
    raw.at("author").get_to(out.author);
    detail::read(raw, "anime", out.anime);
    raw.at("attachments").get_to(out.attachments);
}

/// Somebody wrote a post. The `data` of `post.created`.
struct PostCreated {
    /// The person's `id`, not their nickname.
    std::string user_id{};
    /// The post's `id`.
    std::string post_id{};
    /// What to look for.
    std::string text{};
    /// The anime it is about.
    std::optional<std::string> anime_id;
    /// The episode it is about.
    std::optional<std::int64_t> episode;
    /// The post it answers.
    std::optional<std::string> reply_to;
};

inline void from_json(const nlohmann::json& raw, PostCreated& out) {
    raw.at("userId").get_to(out.user_id);
    raw.at("postId").get_to(out.post_id);
    raw.at("text").get_to(out.text);
    detail::read(raw, "animeId", out.anime_id);
    detail::read(raw, "episode", out.episode);
    detail::read(raw, "replyTo", out.reply_to);
}

/// An address somebody put on their page.
struct ProfileLink {
    /// Which site it is on: `github`, `telegram`, `site`.
    std::string service{};
    /// Its address. Discord gives a page none, so there it is the name alone.
    std::string address{};
    /// What they called it.
    std::optional<std::string> label;
};

inline void from_json(const nlohmann::json& raw, ProfileLink& out) {
    raw.at("service").get_to(out.service);
    raw.at("address").get_to(out.address);
    detail::read(raw, "label", out.label);
}

/// What one text found.
struct SearchResult {
    std::string text{};
    /// The most watched first.
    std::vector<AnimeCard> animes{};
    std::vector<CharacterCard> characters{};
    std::vector<PersonCard> people{};
};

inline void from_json(const nlohmann::json& raw, SearchResult& out) {
    raw.at("text").get_to(out.text);
    raw.at("animes").get_to(out.animes);
    raw.at("characters").get_to(out.characters);
    raw.at("people").get_to(out.people);
}

/// Somebody's work on one anime.
struct StaffCredit {
    /// What they did: Director, Original Creator, Music.
    std::vector<std::string> roles{};
    PersonCard person{};
};

inline void from_json(const nlohmann::json& raw, StaffCredit& out) {
    raw.at("roles").get_to(out.roles);
    raw.at("person").get_to(out.person);
}

/// How much somebody has on their lists.
struct UserCounts {
    std::int64_t animes{};
    /// Episodes they have marked as watched.
    std::int64_t episodes{};
};

inline void from_json(const nlohmann::json& raw, UserCounts& out) {
    raw.at("animes").get_to(out.animes);
    raw.at("episodes").get_to(out.episodes);
}

/// Somebody's profile. What they keep to themselves is `null`.
struct User {
    std::string id{};
    std::string nickname{};
    /// Their page on acyka.cc.
    std::string url{};
    std::optional<std::string> avatar;
    /// Acyka has checked that they are who they say they are.
    bool verified{};
    /// Other names they go by.
    std::vector<std::string> other_names{};
    std::optional<std::string> banner;
    /// The line under their name.
    std::optional<std::string> bio;
    /// The longer text on their page.
    std::optional<std::string> about;
    std::optional<std::string> joined_at;
    std::optional<std::int64_t> follower_count;
    std::optional<std::int64_t> following_count;
    /// The signed-in person follows them. `null` when there is nobody signed in.
    std::optional<bool> followed_by_viewer;
    /// They follow the signed-in person. `null` when there is nobody signed in.
    std::optional<bool> follows_viewer;
    std::optional<UserCounts> counts;
    /// The anime at the top of their page.
    std::optional<AnimeCard> pinned;
    /// Where else they are, in their order.
    std::vector<ProfileLink> links{};
};

inline void from_json(const nlohmann::json& raw, User& out) {
    raw.at("id").get_to(out.id);
    raw.at("nickname").get_to(out.nickname);
    raw.at("url").get_to(out.url);
    detail::read(raw, "avatar", out.avatar);
    raw.at("verified").get_to(out.verified);
    raw.at("otherNames").get_to(out.other_names);
    detail::read(raw, "banner", out.banner);
    detail::read(raw, "bio", out.bio);
    detail::read(raw, "about", out.about);
    detail::read(raw, "joinedAt", out.joined_at);
    detail::read(raw, "followerCount", out.follower_count);
    detail::read(raw, "followingCount", out.following_count);
    detail::read(raw, "followedByViewer", out.followed_by_viewer);
    detail::read(raw, "followsViewer", out.follows_viewer);
    detail::read(raw, "counts", out.counts);
    detail::read(raw, "pinned", out.pinned);
    raw.at("links").get_to(out.links);
}

/// The address of the person who signed in.
struct ViewerEmail {
    /// Where to write to them. `null` when they have none.
    std::optional<std::string> email;
    /// They have shown that the address is theirs.
    std::optional<bool> email_verified;
};

inline void from_json(const nlohmann::json& raw, ViewerEmail& out) {
    detail::read(raw, "email", out.email);
    detail::read(raw, "emailVerified", out.email_verified);
}

/// A character somebody voiced, and the anime it was in.
struct VoicedRole {
    CharacterCard character{};
    AnimeCard anime{};
};

inline void from_json(const nlohmann::json& raw, VoicedRole& out) {
    raw.at("character").get_to(out.character);
    raw.at("anime").get_to(out.anime);
}

/// What a webhook carries. The last is something this version has never heard of,
/// as it came.
using Event = std::variant<
    EpisodeAired,
    ListItemAdded,
    ListItemRemoved,
    AnimeRated,
    PostCreated,
    FollowAdded,
    FollowRemoved,
    nlohmann::json>;

namespace detail {

inline Event event(const std::string& type, const nlohmann::json& data) {
    if (type == "episode.aired") return data.get<EpisodeAired>();
    if (type == "list.item_added") return data.get<ListItemAdded>();
    if (type == "list.item_removed") return data.get<ListItemRemoved>();
    if (type == "anime.rated") return data.get<AnimeRated>();
    if (type == "post.created") return data.get<PostCreated>();
    if (type == "follow.added") return data.get<FollowAdded>();
    if (type == "follow.removed") return data.get<FollowRemoved>();
    return data;
}

}  // namespace detail

/// Every permission an application can be granted for this.
inline const std::vector<std::string>& scopes() {
    static const std::vector<std::string> all = {
        "catalog:read",
        "email",
        "lists:read",
        "lists:write",
        "people:read",
        "profile",
        "social:read",
        "social:write",
    };
    return all;
}

}  // namespace acyka
