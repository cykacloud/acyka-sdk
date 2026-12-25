// Generated from the schema. Do not edit.

using System.Text.Json;
using System.Text.Json.Serialization;

namespace Acyka;

/// <summary>One page of a list. For LINQ, use <c>Nodes</c>.</summary>
/// <param name="Next">Where the page after this one starts; null on the last.</param>
public sealed record Page<T>(
    [property: JsonPropertyName("nodes")] IReadOnlyList<T> Nodes,
    [property: JsonPropertyName("next")] string? Next = null)
{
    // So `foreach` works on the page itself. A method and not `IEnumerable<T>`:
    // System.Text.Json reads anything with that interface as a JSON array.
    public IEnumerator<T> GetEnumerator() => Nodes.GetEnumerator();
}

/// <summary>What a webhook carries.</summary>
public interface IEvent;

/// <summary>Something this version has never heard of, as it came.</summary>
public sealed record UnknownEvent(JsonElement Data) : IEvent;

internal static class Events
{
    internal static IEvent Read(string type, JsonElement data) => type switch
    {
        "episode.aired" => data.Deserialize<EpisodeAired>()!,
        "list.item_added" => data.Deserialize<ListItemAdded>()!,
        "list.item_removed" => data.Deserialize<ListItemRemoved>()!,
        "anime.rated" => data.Deserialize<AnimeRated>()!,
        "post.created" => data.Deserialize<PostCreated>()!,
        "follow.added" => data.Deserialize<FollowAdded>()!,
        "follow.removed" => data.Deserialize<FollowRemoved>()!,
        _ => new UnknownEvent(data),
    };
}

/// <summary>
/// An episode on the schedule.
/// </summary>
/// <param name="Date">The day it airs, in UTC.</param>
/// <param name="Aired">It has aired already.</param>
/// <param name="Available">It can be watched on Acyka already.</param>
/// <param name="At">The moment it airs. <c>null</c> when only the day is known.</param>
public sealed record Airing(
    [property: JsonPropertyName("episode")] int Episode,
    [property: JsonPropertyName("date")] string Date,
    [property: JsonPropertyName("aired")] bool Aired,
    [property: JsonPropertyName("available")] bool Available,
    [property: JsonPropertyName("at")] string? At = null,
    [property: JsonPropertyName("anime")] AnimeCard? Anime = null);

/// <summary>
/// Everything about one anime that is not a list of its own.
/// </summary>
/// <param name="ShikimoriId">Its number on Shikimori, and in its address on acyka.cc.</param>
/// <param name="Url">Its page on acyka.cc.</param>
/// <param name="Name">The name to show, in the language you ask for.</param>
/// <param name="Adult">It is for adults only. People who have not switched 18+ on never get these.</param>
/// <param name="Names">Every name it has.</param>
/// <param name="OriginalName">The other name, to show under the first. Never the same text twice.</param>
/// <param name="Year">The year it began.</param>
/// <param name="Episodes">How many episodes it has. <c>null</c> when nobody knows yet.</param>
/// <param name="EpisodeMinutes">How long one episode is, in minutes.</param>
public sealed record Anime(
    [property: JsonPropertyName("id")] string Id,
    [property: JsonPropertyName("shikimoriId")] int ShikimoriId,
    [property: JsonPropertyName("url")] string Url,
    [property: JsonPropertyName("name")] string Name,
    [property: JsonPropertyName("kind")] AnimeKind Kind,
    [property: JsonPropertyName("adult")] bool Adult,
    [property: JsonPropertyName("score")] Score Score,
    [property: JsonPropertyName("names")] AnimeNames Names,
    [property: JsonPropertyName("genres")] IReadOnlyList<string> Genres,
    [property: JsonPropertyName("studios")] IReadOnlyList<string> Studios,
    [property: JsonPropertyName("screenshots")] IReadOnlyList<string> Screenshots,
    [property: JsonPropertyName("originalName")] string? OriginalName = null,
    [property: JsonPropertyName("poster")] string? Poster = null,
    [property: JsonPropertyName("status")] AiringStatus? Status = null,
    [property: JsonPropertyName("year")] int? Year = null,
    [property: JsonPropertyName("episodes")] int? Episodes = null,
    [property: JsonPropertyName("description")] string? Description = null,
    [property: JsonPropertyName("airedFrom")] string? AiredFrom = null,
    [property: JsonPropertyName("airedTo")] string? AiredTo = null,
    [property: JsonPropertyName("episodeMinutes")] int? EpisodeMinutes = null,
    [property: JsonPropertyName("ageRating")] AgeRating? AgeRating = null);

/// <summary>
/// An anime as a list shows it.
/// </summary>
/// <param name="ShikimoriId">Its number on Shikimori, and in its address on acyka.cc.</param>
/// <param name="Url">Its page on acyka.cc.</param>
/// <param name="Name">The name to show, in the language you ask for.</param>
/// <param name="Adult">It is for adults only. People who have not switched 18+ on never get these.</param>
/// <param name="OriginalName">The other name, to show under the first. Never the same text twice.</param>
/// <param name="Year">The year it began.</param>
/// <param name="Episodes">How many episodes it has. <c>null</c> when nobody knows yet.</param>
public sealed record AnimeCard(
    [property: JsonPropertyName("id")] string Id,
    [property: JsonPropertyName("shikimoriId")] int ShikimoriId,
    [property: JsonPropertyName("url")] string Url,
    [property: JsonPropertyName("name")] string Name,
    [property: JsonPropertyName("kind")] AnimeKind Kind,
    [property: JsonPropertyName("adult")] bool Adult,
    [property: JsonPropertyName("score")] Score Score,
    [property: JsonPropertyName("originalName")] string? OriginalName = null,
    [property: JsonPropertyName("poster")] string? Poster = null,
    [property: JsonPropertyName("status")] AiringStatus? Status = null,
    [property: JsonPropertyName("year")] int? Year = null,
    [property: JsonPropertyName("episodes")] int? Episodes = null);

/// <summary>
/// A list of anime, with an owner and sometimes with members.
/// </summary>
/// <param name="Code">The last part of its address.</param>
/// <param name="Url">Its page on acyka.cc.</param>
/// <param name="Color"><c>#RRGGBB</c>.</param>
/// <param name="Posters">The three newest posters.</param>
/// <param name="Size">How many anime are in it.</param>
/// <param name="Saves">How many people keep it saved.</param>
/// <param name="Genres">The eight genres most of it is, by the English names <c>genres</c> gives.</param>
/// <param name="Rights">What the reader may do here.</param>
/// <param name="Groups">Its named parts, in order.</param>
/// <param name="Name"><c>null</c> when nobody has named it: show it as its status.</param>
/// <param name="Status">The status everything in it has. <c>null</c> for a list that is not about one.</param>
public sealed record AnimeList(
    [property: JsonPropertyName("id")] string Id,
    [property: JsonPropertyName("code")] string Code,
    [property: JsonPropertyName("url")] string Url,
    [property: JsonPropertyName("color")] string Color,
    [property: JsonPropertyName("posters")] IReadOnlyList<string> Posters,
    [property: JsonPropertyName("public")] bool Public,
    [property: JsonPropertyName("size")] int Size,
    [property: JsonPropertyName("about")] string About,
    [property: JsonPropertyName("createdAt")] string CreatedAt,
    [property: JsonPropertyName("updatedAt")] string UpdatedAt,
    [property: JsonPropertyName("saves")] int Saves,
    [property: JsonPropertyName("genres")] IReadOnlyList<string> Genres,
    [property: JsonPropertyName("commentCount")] int CommentCount,
    [property: JsonPropertyName("owner")] UserCard Owner,
    [property: JsonPropertyName("rights")] ListRights Rights,
    [property: JsonPropertyName("groups")] IReadOnlyList<ListGroup> Groups,
    [property: JsonPropertyName("name")] string? Name = null,
    [property: JsonPropertyName("status")] WatchStatus? Status = null,
    [property: JsonPropertyName("cover")] string? Cover = null);

/// <summary>
/// A list as a page of lists shows it.
/// </summary>
/// <param name="Code">The last part of its address.</param>
/// <param name="Url">Its page on acyka.cc.</param>
/// <param name="Color"><c>#RRGGBB</c>.</param>
/// <param name="Posters">The three newest posters.</param>
/// <param name="Size">How many anime are in it.</param>
/// <param name="Name"><c>null</c> when nobody has named it: show it as its status.</param>
/// <param name="Status">The status everything in it has. <c>null</c> for a list that is not about one.</param>
public sealed record AnimeListCard(
    [property: JsonPropertyName("id")] string Id,
    [property: JsonPropertyName("code")] string Code,
    [property: JsonPropertyName("url")] string Url,
    [property: JsonPropertyName("color")] string Color,
    [property: JsonPropertyName("posters")] IReadOnlyList<string> Posters,
    [property: JsonPropertyName("public")] bool Public,
    [property: JsonPropertyName("size")] int Size,
    [property: JsonPropertyName("name")] string? Name = null,
    [property: JsonPropertyName("status")] WatchStatus? Status = null,
    [property: JsonPropertyName("cover")] string? Cover = null);

/// <summary>
/// Every name an anime has.
/// </summary>
public sealed record AnimeNames(
    [property: JsonPropertyName("synonyms")] IReadOnlyList<string> Synonyms,
    [property: JsonPropertyName("english")] string? English = null,
    [property: JsonPropertyName("romaji")] string? Romaji = null,
    [property: JsonPropertyName("native")] string? Native = null,
    [property: JsonPropertyName("russian")] string? Russian = null);

/// <summary>
/// Somebody scored an anime, or took the score back. The <c>data</c> of
/// <c>anime.rated</c>.
/// </summary>
/// <param name="UserId">The person's <c>id</c>, not their nickname.</param>
/// <param name="AnimeId">The anime's <c>id</c>, as an answer gave it.</param>
/// <param name="ShikimoriId">Its number on Shikimori.</param>
/// <param name="Score">From 1 to 10. <c>null</c> when it was taken back.</param>
public sealed record AnimeRated(
    [property: JsonPropertyName("userId")] string UserId,
    [property: JsonPropertyName("animeId")] string AnimeId,
    [property: JsonPropertyName("shikimoriId")] int ShikimoriId,
    [property: JsonPropertyName("score")] int? Score = null) : IEvent;

/// <summary>
/// An anime somebody is in or worked on.
/// </summary>
/// <param name="Roles">What they were there: Main, Supporting, Director.</param>
public sealed record Appearance(
    [property: JsonPropertyName("roles")] IReadOnlyList<string> Roles,
    [property: JsonPropertyName("anime")] AnimeCard Anime);

/// <summary>
/// A file sent with a post.
/// </summary>
/// <param name="Bytes">Its size in bytes.</param>
/// <param name="Kind"><c>null</c> for a kind this schema has no word for.</param>
/// <param name="Name">The name it was sent under.</param>
/// <param name="Width">In pixels. <c>null</c> for what is not a picture or a video.</param>
/// <param name="DurationMs">How long it plays, in milliseconds.</param>
public sealed record Attachment(
    [property: JsonPropertyName("url")] string Url,
    [property: JsonPropertyName("bytes")] int Bytes,
    [property: JsonPropertyName("mime")] string Mime,
    [property: JsonPropertyName("kind")] AttachmentKind? Kind = null,
    [property: JsonPropertyName("name")] string? Name = null,
    [property: JsonPropertyName("width")] int? Width = null,
    [property: JsonPropertyName("height")] int? Height = null,
    [property: JsonPropertyName("durationMs")] int? DurationMs = null);

/// <summary>
/// Somebody in an anime.
/// </summary>
/// <param name="Url">Their page on acyka.cc.</param>
/// <param name="AnimeCount">How many anime they are in.</param>
/// <param name="Voices">Everybody who voiced them, the Japanese voice first.</param>
public sealed record Character(
    [property: JsonPropertyName("id")] string Id,
    [property: JsonPropertyName("shikimoriId")] int ShikimoriId,
    [property: JsonPropertyName("url")] string Url,
    [property: JsonPropertyName("name")] string Name,
    [property: JsonPropertyName("animeCount")] int AnimeCount,
    [property: JsonPropertyName("voices")] IReadOnlyList<Voice> Voices,
    [property: JsonPropertyName("originalName")] string? OriginalName = null,
    [property: JsonPropertyName("poster")] string? Poster = null);

/// <summary>
/// A character as a list shows them.
/// </summary>
/// <param name="Url">Their page on acyka.cc.</param>
public sealed record CharacterCard(
    [property: JsonPropertyName("id")] string Id,
    [property: JsonPropertyName("shikimoriId")] int ShikimoriId,
    [property: JsonPropertyName("url")] string Url,
    [property: JsonPropertyName("name")] string Name,
    [property: JsonPropertyName("originalName")] string? OriginalName = null,
    [property: JsonPropertyName("poster")] string? Poster = null);

/// <summary>
/// A character in one anime.
/// </summary>
/// <param name="Main">One of the main characters.</param>
/// <param name="Voices">Who voiced them in this anime, the Japanese voice first.</param>
public sealed record CharacterCredit(
    [property: JsonPropertyName("main")] bool Main,
    [property: JsonPropertyName("roles")] IReadOnlyList<string> Roles,
    [property: JsonPropertyName("character")] CharacterCard Character,
    [property: JsonPropertyName("voices")] IReadOnlyList<Voice> Voices);

/// <summary>
/// What somebody has about one anime: a status, an episode, a score.
/// </summary>
/// <param name="Episode">The last episode watched. 0 before the first.</param>
/// <param name="Status"><c>null</c> when it is under no status and only watched or scored.</param>
/// <param name="Score">From 1 to 10. <c>null</c> until they score it.</param>
public sealed record Entry(
    [property: JsonPropertyName("episode")] int Episode,
    [property: JsonPropertyName("rewatching")] bool Rewatching,
    [property: JsonPropertyName("updatedAt")] string UpdatedAt,
    [property: JsonPropertyName("anime")] AnimeCard Anime,
    [property: JsonPropertyName("status")] WatchStatus? Status = null,
    [property: JsonPropertyName("score")] int? Score = null);

/// <summary>
/// An episode has aired and can be watched on Acyka. It is about the catalogue,
/// so every application hears it. The <c>data</c> of <c>episode.aired</c>.
/// </summary>
/// <param name="AnimeId">The anime's <c>id</c>, as an answer gave it.</param>
/// <param name="ShikimoriId">Its number on Shikimori.</param>
/// <param name="Episode">The last episode watched.</param>
public sealed record EpisodeAired(
    [property: JsonPropertyName("animeId")] string AnimeId,
    [property: JsonPropertyName("shikimoriId")] int ShikimoriId,
    [property: JsonPropertyName("episode")] int Episode) : IEvent;

/// <summary>
/// Frames from one episode.
/// </summary>
public sealed record EpisodeFrames(
    [property: JsonPropertyName("episode")] int Episode,
    [property: JsonPropertyName("frames")] IReadOnlyList<string> Frames);

/// <summary>
/// Somebody started following somebody. The <c>data</c> of <c>follow.added</c>.
/// </summary>
/// <param name="UserId">Who follows.</param>
/// <param name="FollowedId">Whom they follow.</param>
public sealed record FollowAdded(
    [property: JsonPropertyName("userId")] string UserId,
    [property: JsonPropertyName("followedId")] string FollowedId) : IEvent;

/// <summary>
/// Somebody stopped following somebody. The <c>data</c> of <c>follow.removed</c>.
/// </summary>
/// <param name="UserId">Who followed.</param>
/// <param name="FollowedId">Whom they followed.</param>
public sealed record FollowRemoved(
    [property: JsonPropertyName("userId")] string UserId,
    [property: JsonPropertyName("followedId")] string FollowedId) : IEvent;

/// <summary>
/// One anime of a franchise.
/// </summary>
/// <param name="Current">The one you asked about.</param>
public sealed record FranchiseEntry(
    [property: JsonPropertyName("current")] bool Current,
    [property: JsonPropertyName("anime")] AnimeCard Anime);

/// <summary>
/// A named part of a list.
/// </summary>
public sealed record ListGroup(
    [property: JsonPropertyName("id")] string Id,
    [property: JsonPropertyName("name")] string Name,
    [property: JsonPropertyName("position")] int Position);

/// <summary>
/// An anime in a list.
/// </summary>
/// <param name="Position">Its place in that part.</param>
/// <param name="GroupId">The part of the list it is in. <c>null</c> when it is in none.</param>
public sealed record ListItem(
    [property: JsonPropertyName("position")] int Position,
    [property: JsonPropertyName("addedAt")] string AddedAt,
    [property: JsonPropertyName("anime")] AnimeCard Anime,
    [property: JsonPropertyName("groupId")] string? GroupId = null,
    [property: JsonPropertyName("note")] string? Note = null);

/// <summary>
/// Somebody put an anime in a list of theirs. The <c>data</c> of <c>list.item_added</c>.
/// </summary>
/// <param name="UserId">Whose list it is.</param>
/// <param name="ListCode">The <c>code</c> of the list.</param>
/// <param name="AnimeId">The anime's <c>id</c>, as an answer gave it.</param>
/// <param name="ShikimoriId">Its number on Shikimori.</param>
/// <param name="Status">The status the list is for. <c>null</c> for a list that is not about one.</param>
public sealed record ListItemAdded(
    [property: JsonPropertyName("userId")] string UserId,
    [property: JsonPropertyName("listCode")] string ListCode,
    [property: JsonPropertyName("animeId")] string AnimeId,
    [property: JsonPropertyName("shikimoriId")] int ShikimoriId,
    [property: JsonPropertyName("status")] WatchStatus? Status = null) : IEvent;

/// <summary>
/// Somebody took an anime out of a list of theirs. The <c>data</c> of
/// <c>list.item_removed</c>.
/// </summary>
/// <param name="UserId">Whose list it is.</param>
/// <param name="ListCode">The <c>code</c> of the list.</param>
/// <param name="AnimeId">The anime's <c>id</c>, as an answer gave it.</param>
/// <param name="ShikimoriId">Its number on Shikimori.</param>
/// <param name="Status">The status the list is for. <c>null</c> for a list that is not about one.</param>
public sealed record ListItemRemoved(
    [property: JsonPropertyName("userId")] string UserId,
    [property: JsonPropertyName("listCode")] string ListCode,
    [property: JsonPropertyName("animeId")] string AnimeId,
    [property: JsonPropertyName("shikimoriId")] int ShikimoriId,
    [property: JsonPropertyName("status")] WatchStatus? Status = null) : IEvent;

/// <summary>
/// What the reader may do to a list.
/// </summary>
public sealed record ListRights(
    [property: JsonPropertyName("owner")] bool Owner,
    [property: JsonPropertyName("member")] bool Member,
    [property: JsonPropertyName("add")] bool Add,
    [property: JsonPropertyName("remove")] bool Remove,
    [property: JsonPropertyName("arrange")] bool Arrange,
    [property: JsonPropertyName("edit")] bool Edit);

/// <summary>
/// Somebody's lists in numbers.
/// </summary>
/// <param name="Episodes">Episodes watched.</param>
/// <param name="Minutes">Minutes watched.</param>
/// <param name="Rated">How many anime they scored.</param>
/// <param name="AverageScore">The average of their scores. <c>null</c> when they gave none.</param>
public sealed record ListStats(
    [property: JsonPropertyName("planned")] int Planned,
    [property: JsonPropertyName("watching")] int Watching,
    [property: JsonPropertyName("rewatching")] int Rewatching,
    [property: JsonPropertyName("paused")] int Paused,
    [property: JsonPropertyName("done")] int Done,
    [property: JsonPropertyName("dropped")] int Dropped,
    [property: JsonPropertyName("episodes")] int Episodes,
    [property: JsonPropertyName("minutes")] int Minutes,
    [property: JsonPropertyName("rated")] int Rated,
    [property: JsonPropertyName("averageScore")] double? AverageScore = null);

/// <summary>
/// Somebody who made an anime or voiced a character.
/// </summary>
/// <param name="Url">Their page on acyka.cc.</param>
/// <param name="AnimeCount">How many anime they worked on.</param>
/// <param name="RoleCount">How many characters they voiced.</param>
/// <param name="NativeName">Their name in Japanese script.</param>
public sealed record Person(
    [property: JsonPropertyName("id")] string Id,
    [property: JsonPropertyName("shikimoriId")] int ShikimoriId,
    [property: JsonPropertyName("url")] string Url,
    [property: JsonPropertyName("name")] string Name,
    [property: JsonPropertyName("voiceActor")] bool VoiceActor,
    [property: JsonPropertyName("mangaka")] bool Mangaka,
    [property: JsonPropertyName("producer")] bool Producer,
    [property: JsonPropertyName("animeCount")] int AnimeCount,
    [property: JsonPropertyName("roleCount")] int RoleCount,
    [property: JsonPropertyName("originalName")] string? OriginalName = null,
    [property: JsonPropertyName("poster")] string? Poster = null,
    [property: JsonPropertyName("nativeName")] string? NativeName = null,
    [property: JsonPropertyName("website")] string? Website = null);

/// <summary>
/// Somebody as a list shows them.
/// </summary>
/// <param name="Url">Their page on acyka.cc.</param>
public sealed record PersonCard(
    [property: JsonPropertyName("id")] string Id,
    [property: JsonPropertyName("shikimoriId")] int ShikimoriId,
    [property: JsonPropertyName("url")] string Url,
    [property: JsonPropertyName("name")] string Name,
    [property: JsonPropertyName("originalName")] string? OriginalName = null,
    [property: JsonPropertyName("poster")] string? Poster = null);

/// <summary>
/// Something somebody wrote: on their timeline, about an anime, or under
/// another post.
/// </summary>
/// <param name="Text">What is between two <c>||</c> is a spoiler: show it when it is asked for.</param>
/// <param name="Score">Votes up less votes down.</param>
/// <param name="Replies">How many answers it has.</param>
/// <param name="Attachments">Pictures, video and sound sent with it.</param>
/// <param name="Episode">The episode it is about.</param>
/// <param name="ReplyTo">The post it answers.</param>
/// <param name="Anime">The anime it is about.</param>
public sealed record Post(
    [property: JsonPropertyName("id")] string Id,
    [property: JsonPropertyName("text")] string Text,
    [property: JsonPropertyName("createdAt")] string CreatedAt,
    [property: JsonPropertyName("likes")] int Likes,
    [property: JsonPropertyName("score")] int Score,
    [property: JsonPropertyName("replies")] int Replies,
    [property: JsonPropertyName("author")] UserCard Author,
    [property: JsonPropertyName("attachments")] IReadOnlyList<Attachment> Attachments,
    [property: JsonPropertyName("episode")] int? Episode = null,
    [property: JsonPropertyName("replyTo")] string? ReplyTo = null,
    [property: JsonPropertyName("anime")] AnimeCard? Anime = null);

/// <summary>
/// Somebody wrote a post. The <c>data</c> of <c>post.created</c>.
/// </summary>
/// <param name="UserId">The person's <c>id</c>, not their nickname.</param>
/// <param name="PostId">The post's <c>id</c>.</param>
/// <param name="Text">What to look for.</param>
/// <param name="AnimeId">The anime it is about.</param>
/// <param name="Episode">The episode it is about.</param>
/// <param name="ReplyTo">The post it answers.</param>
public sealed record PostCreated(
    [property: JsonPropertyName("userId")] string UserId,
    [property: JsonPropertyName("postId")] string PostId,
    [property: JsonPropertyName("text")] string Text,
    [property: JsonPropertyName("animeId")] string? AnimeId = null,
    [property: JsonPropertyName("episode")] int? Episode = null,
    [property: JsonPropertyName("replyTo")] string? ReplyTo = null) : IEvent;

/// <summary>
/// An address somebody put on their page.
/// </summary>
/// <param name="Service">Which site it is on: <c>github</c>, <c>telegram</c>, <c>site</c>.</param>
/// <param name="Address">Its address. Discord gives a page none, so there it is the name alone.</param>
/// <param name="Label">What they called it.</param>
public sealed record ProfileLink(
    [property: JsonPropertyName("service")] string Service,
    [property: JsonPropertyName("address")] string Address,
    [property: JsonPropertyName("label")] string? Label = null);

/// <summary>
/// What people think of an anime, out of ten.
/// </summary>
/// <param name="Votes">How many scores were given on Acyka.</param>
/// <param name="Value">The one number to show. <c>null</c> until there is something to count.</param>
/// <param name="Acyka">The average of the scores given on Acyka.</param>
/// <param name="Outside">The score it has outside Acyka.</param>
public sealed record Score(
    [property: JsonPropertyName("votes")] int Votes,
    [property: JsonPropertyName("value")] double? Value = null,
    [property: JsonPropertyName("acyka")] double? Acyka = null,
    [property: JsonPropertyName("outside")] double? Outside = null);

/// <summary>
/// What one text found.
/// </summary>
/// <param name="Animes">The most watched first.</param>
public sealed record SearchResult(
    [property: JsonPropertyName("text")] string Text,
    [property: JsonPropertyName("animes")] IReadOnlyList<AnimeCard> Animes,
    [property: JsonPropertyName("characters")] IReadOnlyList<CharacterCard> Characters,
    [property: JsonPropertyName("people")] IReadOnlyList<PersonCard> People);

/// <summary>
/// Somebody's work on one anime.
/// </summary>
/// <param name="Roles">What they did: Director, Original Creator, Music.</param>
public sealed record StaffCredit(
    [property: JsonPropertyName("roles")] IReadOnlyList<string> Roles,
    [property: JsonPropertyName("person")] PersonCard Person);

/// <summary>
/// Somebody's profile. What they keep to themselves is <c>null</c>.
/// </summary>
/// <param name="Url">Their page on acyka.cc.</param>
/// <param name="Verified">Acyka has checked that they are who they say they are.</param>
/// <param name="OtherNames">Other names they go by.</param>
/// <param name="Links">Where else they are, in their order.</param>
/// <param name="Bio">The line under their name.</param>
/// <param name="About">The longer text on their page.</param>
/// <param name="FollowedByViewer">The signed-in person follows them. <c>null</c> when there is nobody signed in.</param>
/// <param name="FollowsViewer">They follow the signed-in person. <c>null</c> when there is nobody signed in.</param>
/// <param name="Pinned">The anime at the top of their page.</param>
public sealed record User(
    [property: JsonPropertyName("id")] string Id,
    [property: JsonPropertyName("nickname")] string Nickname,
    [property: JsonPropertyName("url")] string Url,
    [property: JsonPropertyName("verified")] bool Verified,
    [property: JsonPropertyName("otherNames")] IReadOnlyList<string> OtherNames,
    [property: JsonPropertyName("links")] IReadOnlyList<ProfileLink> Links,
    [property: JsonPropertyName("avatar")] string? Avatar = null,
    [property: JsonPropertyName("banner")] string? Banner = null,
    [property: JsonPropertyName("bio")] string? Bio = null,
    [property: JsonPropertyName("about")] string? About = null,
    [property: JsonPropertyName("joinedAt")] string? JoinedAt = null,
    [property: JsonPropertyName("followerCount")] int? FollowerCount = null,
    [property: JsonPropertyName("followingCount")] int? FollowingCount = null,
    [property: JsonPropertyName("followedByViewer")] bool? FollowedByViewer = null,
    [property: JsonPropertyName("followsViewer")] bool? FollowsViewer = null,
    [property: JsonPropertyName("counts")] UserCounts? Counts = null,
    [property: JsonPropertyName("pinned")] AnimeCard? Pinned = null);

/// <summary>
/// Somebody with an account, as a list shows them.
/// </summary>
/// <param name="Url">Their page on acyka.cc.</param>
/// <param name="Verified">Acyka has checked that they are who they say they are.</param>
public sealed record UserCard(
    [property: JsonPropertyName("id")] string Id,
    [property: JsonPropertyName("nickname")] string Nickname,
    [property: JsonPropertyName("url")] string Url,
    [property: JsonPropertyName("verified")] bool Verified,
    [property: JsonPropertyName("avatar")] string? Avatar = null);

/// <summary>
/// How much somebody has on their lists.
/// </summary>
/// <param name="Episodes">Episodes they have marked as watched.</param>
public sealed record UserCounts(
    [property: JsonPropertyName("animes")] int Animes,
    [property: JsonPropertyName("episodes")] int Episodes);

/// <summary>
/// The address of the person who signed in.
/// </summary>
/// <param name="Email">Where to write to them. <c>null</c> when they have none.</param>
/// <param name="EmailVerified">They have shown that the address is theirs.</param>
public sealed record ViewerEmail(
    [property: JsonPropertyName("email")] string? Email = null,
    [property: JsonPropertyName("emailVerified")] bool? EmailVerified = null);

/// <summary>
/// Who speaks for a character, and in which language.
/// </summary>
/// <param name="Language">A language tag: <c>ja</c> for the original. <c>null</c> when nobody has said.</param>
public sealed record Voice(
    [property: JsonPropertyName("person")] PersonCard Person,
    [property: JsonPropertyName("language")] string? Language = null);

/// <summary>
/// A character somebody voiced, and the anime it was in.
/// </summary>
public sealed record VoicedRole(
    [property: JsonPropertyName("character")] CharacterCard Character,
    [property: JsonPropertyName("anime")] AnimeCard Anime);

/// <summary>Every permission an application can be granted for this.</summary>
public static class Scopes
{
    public static readonly IReadOnlyList<string> All =
    [
        "catalog:read",
        "email",
        "lists:read",
        "lists:write",
        "people:read",
        "profile",
        "social:read",
        "social:write",
    ];
}
