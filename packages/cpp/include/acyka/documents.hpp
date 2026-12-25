// Generated from the schema. Do not edit.
#pragma once

#include "acyka/core.hpp"

namespace acyka::documents {

inline const question anime{
    "anime",
    "query anime($id:ID$shikimoriId:Int$lang:Lang=EN){anime(id:$id shikimoriId:$shikimoriId){"
    "...Anime}}fragment Anime on Anime{...AnimeCard names{...AnimeNames}"
    "description(lang:$lang)airedFrom airedTo episodeMinutes ageRating "
    "genres(lang:$lang)studios screenshots}fragment AnimeCard on Anime{id shikimoriId url "
    "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
    "...Score}}fragment Score on Score{value acyka votes outside}fragment AnimeNames on "
    "AnimeNames{english romaji native russian synonyms}",
    {"anime"},
    false,
    false,
};

inline const question catalog{
    "catalog",
    "query catalog($text:String$kinds:[AnimeKind!]$statuses:[AiringStatus!]$genres:[String!]$"
    "ageRatings:[AgeRating!]$minScore:Float$yearFrom:Int$yearTo:Int$hasPoster:Boolean$hideDon"
    "ghua:Boolean$hideCgi:Boolean$sort:AnimeSort=POPULAR$first:Int=30$after:String$lang:Lang="
    "EN){catalog(filter:{text:$text kinds:$kinds statuses:$statuses genres:$genres "
    "ageRatings:$ageRatings minScore:$minScore yearFrom:$yearFrom yearTo:$yearTo "
    "hasPoster:$hasPoster hideDonghua:$hideDonghua hideCgi:$hideCgi}sort:$sort first:$first "
    "after:$after){nodes{...AnimeCard}next}}fragment AnimeCard on Anime{id shikimoriId url "
    "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
    "...Score}}fragment Score on Score{value acyka votes outside}",
    {"catalog"},
    false,
    false,
};

inline const question anime_count{
    "animeCount",
    "query animeCount($text:String$kinds:[AnimeKind!]$statuses:[AiringStatus!]$genres:[String"
    "!]$ageRatings:[AgeRating!]$minScore:Float$yearFrom:Int$yearTo:Int$hasPoster:Boolean$hide"
    "Donghua:Boolean$hideCgi:Boolean){animeCount(filter:{text:$text kinds:$kinds "
    "statuses:$statuses genres:$genres ageRatings:$ageRatings minScore:$minScore "
    "yearFrom:$yearFrom yearTo:$yearTo hasPoster:$hasPoster hideDonghua:$hideDonghua "
    "hideCgi:$hideCgi})}",
    {"animeCount"},
    false,
    false,
};

inline const question random_anime{
    "randomAnime",
    "query randomAnime($lang:Lang=EN){randomAnime{...Anime}}fragment Anime on Anime{"
    "...AnimeCard names{...AnimeNames}description(lang:$lang)airedFrom airedTo episodeMinutes "
    "ageRating genres(lang:$lang)studios screenshots}fragment AnimeCard on Anime{id "
    "shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes "
    "adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment "
    "AnimeNames on AnimeNames{english romaji native russian synonyms}",
    {"randomAnime"},
    false,
    false,
};

inline const question genres{
    "genres",
    "query genres($lang:Lang=EN){genres(lang:$lang)}",
    {"genres"},
    false,
    false,
};

inline const question schedule{
    "schedule",
    "query schedule($lang:Lang=EN){schedule{...Airing}}fragment Airing on Airing{episode date "
    "at aired available anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url "
    "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
    "...Score}}fragment Score on Score{value acyka votes outside}",
    {"schedule"},
    false,
    false,
};

inline const question search{
    "search",
    "query search($text:String!$lang:Lang=EN){search(text:$text){...SearchResult}}fragment "
    "SearchResult on SearchResult{text animes{...AnimeCard}characters{...CharacterCard}people{"
    "...PersonCard}}fragment AnimeCard on Anime{id shikimoriId url "
    "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
    "...Score}}fragment Score on Score{value acyka votes outside}fragment CharacterCard on "
    "Character{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}fragment "
    "PersonCard on Person{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}",
    {"search"},
    false,
    false,
};

inline const question anime_characters{
    "animeCharacters",
    "query animeCharacters($id:ID!$first:Int=30$after:String$lang:Lang=EN){anime(id:$id){"
    "characters(first:$first after:$after){nodes{...CharacterCredit}next}}}fragment "
    "CharacterCredit on CharacterCredit{main roles character{...CharacterCard}voices{...Voice}"
    "}fragment CharacterCard on Character{id shikimoriId url "
    "name(lang:$lang)originalName(lang:$lang)poster}fragment Voice on Voice{language person{"
    "...PersonCard}}fragment PersonCard on Person{id shikimoriId url "
    "name(lang:$lang)originalName(lang:$lang)poster}",
    {"anime", "characters"},
    false,
    false,
};

inline const question anime_staff{
    "animeStaff",
    "query animeStaff($id:ID!$first:Int=30$after:String$lang:Lang=EN){anime(id:$id){"
    "staff(first:$first after:$after){nodes{...StaffCredit}next}}}fragment StaffCredit on "
    "StaffCredit{roles person{...PersonCard}}fragment PersonCard on Person{id shikimoriId url "
    "name(lang:$lang)originalName(lang:$lang)poster}",
    {"anime", "staff"},
    false,
    false,
};

inline const question anime_franchise{
    "animeFranchise",
    "query animeFranchise($id:ID!$lang:Lang=EN){anime(id:$id){franchise{...FranchiseEntry}}}"
    "fragment FranchiseEntry on FranchiseEntry{current anime{...AnimeCard}}fragment AnimeCard "
    "on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status "
    "year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}",
    {"anime", "franchise"},
    false,
    false,
};

inline const question similar_anime{
    "similarAnime",
    "query similarAnime($id:ID!$lang:Lang=EN){anime(id:$id){similar{...AnimeCard}}}fragment "
    "AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster "
    "kind status year episodes adult score{...Score}}fragment Score on Score{value acyka "
    "votes outside}",
    {"anime", "similar"},
    false,
    false,
};

inline const question episode_frames{
    "episodeFrames",
    "query episodeFrames($id:ID!){anime(id:$id){episodeFrames{...EpisodeFrames}}}fragment "
    "EpisodeFrames on EpisodeFrames{episode frames}",
    {"anime", "episodeFrames"},
    false,
    false,
};

inline const question character{
    "character",
    "query character($id:ID!$lang:Lang=EN){character(id:$id){...Character}}fragment Character "
    "on Character{...CharacterCard animeCount voices{...Voice}}fragment CharacterCard on "
    "Character{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}fragment "
    "Voice on Voice{language person{...PersonCard}}fragment PersonCard on Person{id "
    "shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}",
    {"character"},
    false,
    false,
};

inline const question character_anime{
    "characterAnime",
    "query characterAnime($id:ID!$first:Int=30$after:String$lang:Lang=EN){character(id:$id){"
    "animes(first:$first after:$after){nodes{...Appearance}next}}}fragment Appearance on "
    "Appearance{roles anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url "
    "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
    "...Score}}fragment Score on Score{value acyka votes outside}",
    {"character", "animes"},
    false,
    false,
};

inline const question person{
    "person",
    "query person($id:ID!$lang:Lang=EN){person(id:$id){...Person}}fragment Person on Person{"
    "...PersonCard nativeName website voiceActor mangaka producer animeCount roleCount}"
    "fragment PersonCard on Person{id shikimoriId url "
    "name(lang:$lang)originalName(lang:$lang)poster}",
    {"person"},
    false,
    false,
};

inline const question person_anime{
    "personAnime",
    "query personAnime($id:ID!$first:Int=30$after:String$lang:Lang=EN){person(id:$id){"
    "animes(first:$first after:$after){nodes{...Appearance}next}}}fragment Appearance on "
    "Appearance{roles anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url "
    "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
    "...Score}}fragment Score on Score{value acyka votes outside}",
    {"person", "animes"},
    false,
    false,
};

inline const question person_roles{
    "personRoles",
    "query personRoles($id:ID!$first:Int=30$after:String$lang:Lang=EN){person(id:$id){"
    "roles(first:$first after:$after){nodes{...VoicedRole}next}}}fragment VoicedRole on "
    "VoicedRole{character{...CharacterCard}anime{...AnimeCard}}fragment CharacterCard on "
    "Character{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}fragment "
    "AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster "
    "kind status year episodes adult score{...Score}}fragment Score on Score{value acyka "
    "votes outside}",
    {"person", "roles"},
    false,
    false,
};

inline const question viewer{
    "viewer",
    "query viewer($lang:Lang=EN){viewer{user{...User}}}fragment User on User{...UserCard "
    "otherNames banner bio about joinedAt followerCount followingCount followedByViewer "
    "followsViewer counts{...UserCounts}pinned{...AnimeCard}links{...ProfileLink}}fragment "
    "UserCard on User{id nickname url avatar verified}fragment UserCounts on UserCounts{"
    "animes episodes}fragment AnimeCard on Anime{id shikimoriId url "
    "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
    "...Score}}fragment Score on Score{value acyka votes outside}fragment ProfileLink on "
    "ProfileLink{service address label}",
    {"viewer", "user"},
    false,
    false,
};

inline const question viewer_email{
    "viewerEmail",
    "query viewerEmail{viewer{...ViewerEmail}}fragment ViewerEmail on Viewer{email "
    "emailVerified}",
    {"viewer"},
    false,
    false,
};

inline const question viewer_lists{
    "viewerLists",
    "query viewerLists{viewer{lists{...AnimeListCard}}}fragment AnimeListCard on List{id code "
    "url name status color cover posters public size}",
    {"viewer", "lists"},
    false,
    false,
};

inline const question viewer_saved_lists{
    "viewerSavedLists",
    "query viewerSavedLists{viewer{savedLists{...AnimeListCard}}}fragment AnimeListCard on "
    "List{id code url name status color cover posters public size}",
    {"viewer", "savedLists"},
    false,
    false,
};

inline const question viewer_anime{
    "viewerAnime",
    "query viewerAnime($status:WatchStatus$first:Int=30$after:String$lang:Lang=EN){viewer{"
    "animes(status:$status first:$first after:$after){nodes{...Entry}next}}}fragment Entry on "
    "Entry{status episode score rewatching updatedAt anime{...AnimeCard}}fragment AnimeCard "
    "on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status "
    "year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}",
    {"viewer", "animes"},
    false,
    false,
};

inline const question viewer_entry{
    "viewerEntry",
    "query viewerEntry($animeId:ID!$lang:Lang=EN){viewer{anime(id:$animeId){...Entry}}}"
    "fragment Entry on Entry{status episode score rewatching updatedAt anime{...AnimeCard}}"
    "fragment AnimeCard on Anime{id shikimoriId url "
    "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
    "...Score}}fragment Score on Score{value acyka votes outside}",
    {"viewer", "anime"},
    true,
    false,
};

inline const question viewer_posts{
    "viewerPosts",
    "query viewerPosts($first:Int=30$after:String$lang:Lang=EN){viewer{posts(first:$first "
    "after:$after){nodes{...Post}next}}}fragment Post on Post{id text episode createdAt likes "
    "score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}"
    "fragment UserCard on User{id nickname url avatar verified}fragment AnimeCard on Anime{id "
    "shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes "
    "adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment "
    "Attachment on Attachment{kind url name bytes mime width height durationMs}",
    {"viewer", "posts"},
    false,
    false,
};

inline const question viewer_feed{
    "viewerFeed",
    "query viewerFeed($first:Int=30$after:String$lang:Lang=EN){viewer{feed(first:$first "
    "after:$after){nodes{...Post}next}}}fragment Post on Post{id text episode createdAt likes "
    "score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}"
    "fragment UserCard on User{id nickname url avatar verified}fragment AnimeCard on Anime{id "
    "shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes "
    "adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment "
    "Attachment on Attachment{kind url name bytes mime width height durationMs}",
    {"viewer", "feed"},
    false,
    false,
};

inline const question viewer_vote{
    "viewerVote",
    "query viewerVote($postId:ID!){post(id:$postId){viewerVote}}",
    {"post", "viewerVote"},
    false,
    false,
};

inline const question set_status{
    "setStatus",
    "mutation setStatus($animeId:ID!$status:WatchStatus$lang:Lang=EN){"
    "setStatus(animeId:$animeId status:$status){...Entry}}fragment Entry on Entry{status "
    "episode score rewatching updatedAt anime{...AnimeCard}}fragment AnimeCard on Anime{id "
    "shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes "
    "adult score{...Score}}fragment Score on Score{value acyka votes outside}",
    {"setStatus"},
    false,
    true,
};

inline const question set_progress{
    "setProgress",
    "mutation setProgress($animeId:ID!$episode:Int!$rewatching:Boolean$lang:Lang=EN){"
    "setProgress(animeId:$animeId episode:$episode rewatching:$rewatching){...Entry}}fragment "
    "Entry on Entry{status episode score rewatching updatedAt anime{...AnimeCard}}fragment "
    "AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster "
    "kind status year episodes adult score{...Score}}fragment Score on Score{value acyka "
    "votes outside}",
    {"setProgress"},
    false,
    true,
};

inline const question rate{
    "rate",
    "mutation rate($animeId:ID!$score:Int$lang:Lang=EN){rate(animeId:$animeId score:$score){"
    "...Entry}}fragment Entry on Entry{status episode score rewatching updatedAt anime{"
    "...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url "
    "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
    "...Score}}fragment Score on Score{value acyka votes outside}",
    {"rate"},
    false,
    true,
};

inline const question list{
    "list",
    "query list($code:String!){list(code:$code){...AnimeList}}fragment AnimeList on List{"
    "...AnimeListCard about createdAt updatedAt saves genres commentCount owner{...UserCard}"
    "rights{...ListRights}groups{...ListGroup}}fragment AnimeListCard on List{id code url "
    "name status color cover posters public size}fragment UserCard on User{id nickname url "
    "avatar verified}fragment ListRights on ListRights{owner member add remove arrange edit}"
    "fragment ListGroup on ListGroup{id name position}",
    {"list"},
    false,
    false,
};

inline const question list_items{
    "listItems",
    "query listItems($code:String!$sort:ListSort=ARRANGED$text:String$first:Int=30$after:Stri"
    "ng$lang:Lang=EN){list(code:$code){items(sort:$sort text:$text first:$first after:$after){"
    "nodes{...ListItem}next}}}fragment ListItem on ListItem{position groupId note addedAt "
    "anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url "
    "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
    "...Score}}fragment Score on Score{value acyka votes outside}",
    {"list", "items"},
    false,
    false,
};

inline const question list_comments{
    "listComments",
    "query listComments($code:String!$first:Int=30$after:String$lang:Lang=EN){"
    "list(code:$code){comments(first:$first after:$after){nodes{...Post}next}}}fragment Post "
    "on Post{id text episode createdAt likes score replyTo replies author{...UserCard}anime{"
    "...AnimeCard}attachments{...Attachment}}fragment UserCard on User{id nickname url avatar "
    "verified}fragment AnimeCard on Anime{id shikimoriId url "
    "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
    "...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on "
    "Attachment{kind url name bytes mime width height durationMs}",
    {"list", "comments"},
    false,
    false,
};

inline const question create_list{
    "createList",
    "mutation createList($name:String$status:WatchStatus$color:String){createList(input:{"
    "name:$name status:$status color:$color}){...AnimeList}}fragment AnimeList on List{"
    "...AnimeListCard about createdAt updatedAt saves genres commentCount owner{...UserCard}"
    "rights{...ListRights}groups{...ListGroup}}fragment AnimeListCard on List{id code url "
    "name status color cover posters public size}fragment UserCard on User{id nickname url "
    "avatar verified}fragment ListRights on ListRights{owner member add remove arrange edit}"
    "fragment ListGroup on ListGroup{id name position}",
    {"createList"},
    false,
    true,
};

inline const question update_list{
    "updateList",
    "mutation updateList($id:ID!$name:String$about:String$color:String$public:Boolean){"
    "updateList(id:$id input:{name:$name about:$about color:$color public:$public}){"
    "...AnimeList}}fragment AnimeList on List{...AnimeListCard about createdAt updatedAt "
    "saves genres commentCount owner{...UserCard}rights{...ListRights}groups{...ListGroup}}"
    "fragment AnimeListCard on List{id code url name status color cover posters public size}"
    "fragment UserCard on User{id nickname url avatar verified}fragment ListRights on "
    "ListRights{owner member add remove arrange edit}fragment ListGroup on ListGroup{id name "
    "position}",
    {"updateList"},
    false,
    true,
};

inline const question delete_list{
    "deleteList",
    "mutation deleteList($id:ID!){deleteList(id:$id)}",
    {"deleteList"},
    false,
    true,
};

inline const question add_to_list{
    "addToList",
    "mutation addToList($listId:ID!$animeId:ID!$note:String){addToList(listId:$listId "
    "animeId:$animeId note:$note){...AnimeList}}fragment AnimeList on List{...AnimeListCard "
    "about createdAt updatedAt saves genres commentCount owner{...UserCard}rights{"
    "...ListRights}groups{...ListGroup}}fragment AnimeListCard on List{id code url name "
    "status color cover posters public size}fragment UserCard on User{id nickname url avatar "
    "verified}fragment ListRights on ListRights{owner member add remove arrange edit}fragment "
    "ListGroup on ListGroup{id name position}",
    {"addToList"},
    false,
    true,
};

inline const question remove_from_list{
    "removeFromList",
    "mutation removeFromList($listId:ID!$animeId:ID!){removeFromList(listId:$listId "
    "animeId:$animeId){...AnimeList}}fragment AnimeList on List{...AnimeListCard about "
    "createdAt updatedAt saves genres commentCount owner{...UserCard}rights{...ListRights}"
    "groups{...ListGroup}}fragment AnimeListCard on List{id code url name status color cover "
    "posters public size}fragment UserCard on User{id nickname url avatar verified}fragment "
    "ListRights on ListRights{owner member add remove arrange edit}fragment ListGroup on "
    "ListGroup{id name position}",
    {"removeFromList"},
    false,
    true,
};

inline const question save_list{
    "saveList",
    "mutation saveList($listId:ID!){saveList(listId:$listId){...AnimeList}}fragment AnimeList "
    "on List{...AnimeListCard about createdAt updatedAt saves genres commentCount owner{"
    "...UserCard}rights{...ListRights}groups{...ListGroup}}fragment AnimeListCard on List{id "
    "code url name status color cover posters public size}fragment UserCard on User{id "
    "nickname url avatar verified}fragment ListRights on ListRights{owner member add remove "
    "arrange edit}fragment ListGroup on ListGroup{id name position}",
    {"saveList"},
    false,
    true,
};

inline const question unsave_list{
    "unsaveList",
    "mutation unsaveList($listId:ID!){unsaveList(listId:$listId){...AnimeList}}fragment "
    "AnimeList on List{...AnimeListCard about createdAt updatedAt saves genres commentCount "
    "owner{...UserCard}rights{...ListRights}groups{...ListGroup}}fragment AnimeListCard on "
    "List{id code url name status color cover posters public size}fragment UserCard on User{"
    "id nickname url avatar verified}fragment ListRights on ListRights{owner member add "
    "remove arrange edit}fragment ListGroup on ListGroup{id name position}",
    {"unsaveList"},
    false,
    true,
};

inline const question comment_on_list{
    "commentOnList",
    "mutation commentOnList($listId:ID!$text:String!$animeId:ID$lang:Lang=EN){"
    "commentOnList(listId:$listId text:$text animeId:$animeId){...Post}}fragment Post on Post{"
    "id text episode createdAt likes score replyTo replies author{...UserCard}anime{"
    "...AnimeCard}attachments{...Attachment}}fragment UserCard on User{id nickname url avatar "
    "verified}fragment AnimeCard on Anime{id shikimoriId url "
    "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
    "...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on "
    "Attachment{kind url name bytes mime width height durationMs}",
    {"commentOnList"},
    false,
    true,
};

inline const question user{
    "user",
    "query user($nickname:String!$lang:Lang=EN){user(nickname:$nickname){...User}}fragment "
    "User on User{...UserCard otherNames banner bio about joinedAt followerCount "
    "followingCount followedByViewer followsViewer counts{...UserCounts}pinned{...AnimeCard}"
    "links{...ProfileLink}}fragment UserCard on User{id nickname url avatar verified}fragment "
    "UserCounts on UserCounts{animes episodes}fragment AnimeCard on Anime{id shikimoriId url "
    "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
    "...Score}}fragment Score on Score{value acyka votes outside}fragment ProfileLink on "
    "ProfileLink{service address label}",
    {"user"},
    false,
    false,
};

inline const question search_users{
    "searchUsers",
    "query searchUsers($text:String!$first:Int=4){search(text:$text){users(first:$first){"
    "...UserCard}}}fragment UserCard on User{id nickname url avatar verified}",
    {"search", "users"},
    false,
    false,
};

inline const question user_stats{
    "userStats",
    "query userStats($nickname:String!){user(nickname:$nickname){stats{...ListStats}}}"
    "fragment ListStats on ListStats{planned watching rewatching paused done dropped episodes "
    "minutes rated averageScore}",
    {"user", "stats"},
    true,
    false,
};

inline const question user_lists{
    "userLists",
    "query userLists($nickname:String!$first:Int=30$after:String){user(nickname:$nickname){"
    "lists(first:$first after:$after){nodes{...AnimeListCard}next}}}fragment AnimeListCard on "
    "List{id code url name status color cover posters public size}",
    {"user", "lists"},
    false,
    false,
};

inline const question user_followers{
    "userFollowers",
    "query userFollowers($nickname:String!$first:Int=30$after:String){"
    "user(nickname:$nickname){followers(first:$first after:$after){nodes{...UserCard}next}}}"
    "fragment UserCard on User{id nickname url avatar verified}",
    {"user", "followers"},
    false,
    false,
};

inline const question user_following{
    "userFollowing",
    "query userFollowing($nickname:String!$first:Int=30$after:String){"
    "user(nickname:$nickname){following(first:$first after:$after){nodes{...UserCard}next}}}"
    "fragment UserCard on User{id nickname url avatar verified}",
    {"user", "following"},
    false,
    false,
};

inline const question posts{
    "posts",
    "query posts($author:String$animeId:ID$first:Int=30$after:String$lang:Lang=EN){"
    "posts(author:$author animeId:$animeId first:$first after:$after){nodes{...Post}next}}"
    "fragment Post on Post{id text episode createdAt likes score replyTo replies author{"
    "...UserCard}anime{...AnimeCard}attachments{...Attachment}}fragment UserCard on User{id "
    "nickname url avatar verified}fragment AnimeCard on Anime{id shikimoriId url "
    "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
    "...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on "
    "Attachment{kind url name bytes mime width height durationMs}",
    {"posts"},
    false,
    false,
};

inline const question post{
    "post",
    "query post($id:ID!$lang:Lang=EN){post(id:$id){...Post}}fragment Post on Post{id text "
    "episode createdAt likes score replyTo replies author{...UserCard}anime{...AnimeCard}"
    "attachments{...Attachment}}fragment UserCard on User{id nickname url avatar verified}"
    "fragment AnimeCard on Anime{id shikimoriId url "
    "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
    "...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on "
    "Attachment{kind url name bytes mime width height durationMs}",
    {"post"},
    false,
    false,
};

inline const question replies{
    "replies",
    "query replies($postId:ID!$first:Int=30$after:String$lang:Lang=EN){replies(postId:$postId "
    "first:$first after:$after){nodes{...Post}next}}fragment Post on Post{id text episode "
    "createdAt likes score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{"
    "...Attachment}}fragment UserCard on User{id nickname url avatar verified}fragment "
    "AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster "
    "kind status year episodes adult score{...Score}}fragment Score on Score{value acyka "
    "votes outside}fragment Attachment on Attachment{kind url name bytes mime width height "
    "durationMs}",
    {"replies"},
    false,
    false,
};

inline const question search_posts{
    "searchPosts",
    "query searchPosts($text:String!$first:Int=3$lang:Lang=EN){search(text:$text){"
    "posts(first:$first){...Post}}}fragment Post on Post{id text episode createdAt likes "
    "score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}"
    "fragment UserCard on User{id nickname url avatar verified}fragment AnimeCard on Anime{id "
    "shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes "
    "adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment "
    "Attachment on Attachment{kind url name bytes mime width height durationMs}",
    {"search", "posts"},
    false,
    false,
};

inline const question create_post{
    "createPost",
    "mutation createPost($text:String!$animeId:ID$episode:Int$replyTo:ID$lang:Lang=EN){"
    "createPost(input:{text:$text animeId:$animeId episode:$episode replyTo:$replyTo}){"
    "...Post}}fragment Post on Post{id text episode createdAt likes score replyTo replies "
    "author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}fragment UserCard on "
    "User{id nickname url avatar verified}fragment AnimeCard on Anime{id shikimoriId url "
    "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
    "...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on "
    "Attachment{kind url name bytes mime width height durationMs}",
    {"createPost"},
    false,
    true,
};

inline const question delete_post{
    "deletePost",
    "mutation deletePost($id:ID!){deletePost(id:$id)}",
    {"deletePost"},
    false,
    true,
};

inline const question vote{
    "vote",
    "mutation vote($postId:ID!$value:Int!){vote(postId:$postId value:$value)}",
    {"vote"},
    false,
    true,
};

inline const question follow{
    "follow",
    "mutation follow($userId:ID!){follow(userId:$userId){...UserCard}}fragment UserCard on "
    "User{id nickname url avatar verified}",
    {"follow"},
    false,
    true,
};

inline const question unfollow{
    "unfollow",
    "mutation unfollow($userId:ID!){unfollow(userId:$userId){...UserCard}}fragment UserCard "
    "on User{id nickname url avatar verified}",
    {"unfollow"},
    false,
    true,
};

}  // namespace acyka::documents
