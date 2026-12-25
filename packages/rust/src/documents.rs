//! Generated from the schema. Do not edit.

use crate::core::Question;

pub(crate) const ANIME: Question<'static> = Question {
    name: "anime",
    at: &["anime"],
    maybe: false,
    change: false,
    text: "query anime($id:ID$shikimoriId:Int$lang:Lang=EN){anime(id:$id shikimoriId:$shikimoriId){...Anime}}fragment Anime on Anime{...AnimeCard names{...AnimeNames}description(lang:$lang)airedFrom airedTo episodeMinutes ageRating genres(lang:$lang)studios screenshots}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment AnimeNames on AnimeNames{english romaji native russian synonyms}",
};

pub(crate) const CATALOG: Question<'static> = Question {
    name: "catalog",
    at: &["catalog"],
    maybe: false,
    change: false,
    text: "query catalog($text:String$kinds:[AnimeKind!]$statuses:[AiringStatus!]$genres:[String!]$ageRatings:[AgeRating!]$minScore:Float$yearFrom:Int$yearTo:Int$hasPoster:Boolean$hideDonghua:Boolean$hideCgi:Boolean$sort:AnimeSort=POPULAR$first:Int=30$after:String$lang:Lang=EN){catalog(filter:{text:$text kinds:$kinds statuses:$statuses genres:$genres ageRatings:$ageRatings minScore:$minScore yearFrom:$yearFrom yearTo:$yearTo hasPoster:$hasPoster hideDonghua:$hideDonghua hideCgi:$hideCgi}sort:$sort first:$first after:$after){nodes{...AnimeCard}next}}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}",
};

pub(crate) const ANIME_COUNT: Question<'static> = Question {
    name: "animeCount",
    at: &["animeCount"],
    maybe: false,
    change: false,
    text: "query animeCount($text:String$kinds:[AnimeKind!]$statuses:[AiringStatus!]$genres:[String!]$ageRatings:[AgeRating!]$minScore:Float$yearFrom:Int$yearTo:Int$hasPoster:Boolean$hideDonghua:Boolean$hideCgi:Boolean){animeCount(filter:{text:$text kinds:$kinds statuses:$statuses genres:$genres ageRatings:$ageRatings minScore:$minScore yearFrom:$yearFrom yearTo:$yearTo hasPoster:$hasPoster hideDonghua:$hideDonghua hideCgi:$hideCgi})}",
};

pub(crate) const RANDOM_ANIME: Question<'static> = Question {
    name: "randomAnime",
    at: &["randomAnime"],
    maybe: false,
    change: false,
    text: "query randomAnime($lang:Lang=EN){randomAnime{...Anime}}fragment Anime on Anime{...AnimeCard names{...AnimeNames}description(lang:$lang)airedFrom airedTo episodeMinutes ageRating genres(lang:$lang)studios screenshots}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment AnimeNames on AnimeNames{english romaji native russian synonyms}",
};

pub(crate) const GENRES: Question<'static> = Question {
    name: "genres",
    at: &["genres"],
    maybe: false,
    change: false,
    text: "query genres($lang:Lang=EN){genres(lang:$lang)}",
};

pub(crate) const SCHEDULE: Question<'static> = Question {
    name: "schedule",
    at: &["schedule"],
    maybe: false,
    change: false,
    text: "query schedule($lang:Lang=EN){schedule{...Airing}}fragment Airing on Airing{episode date at aired available anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}",
};

pub(crate) const SEARCH: Question<'static> = Question {
    name: "search",
    at: &["search"],
    maybe: false,
    change: false,
    text: "query search($text:String!$lang:Lang=EN){search(text:$text){...SearchResult}}fragment SearchResult on SearchResult{text animes{...AnimeCard}characters{...CharacterCard}people{...PersonCard}}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment CharacterCard on Character{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}fragment PersonCard on Person{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}",
};

pub(crate) const ANIME_CHARACTERS: Question<'static> = Question {
    name: "animeCharacters",
    at: &["anime", "characters"],
    maybe: false,
    change: false,
    text: "query animeCharacters($id:ID!$first:Int=30$after:String$lang:Lang=EN){anime(id:$id){characters(first:$first after:$after){nodes{...CharacterCredit}next}}}fragment CharacterCredit on CharacterCredit{main roles character{...CharacterCard}voices{...Voice}}fragment CharacterCard on Character{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}fragment Voice on Voice{language person{...PersonCard}}fragment PersonCard on Person{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}",
};

pub(crate) const ANIME_STAFF: Question<'static> = Question {
    name: "animeStaff",
    at: &["anime", "staff"],
    maybe: false,
    change: false,
    text: "query animeStaff($id:ID!$first:Int=30$after:String$lang:Lang=EN){anime(id:$id){staff(first:$first after:$after){nodes{...StaffCredit}next}}}fragment StaffCredit on StaffCredit{roles person{...PersonCard}}fragment PersonCard on Person{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}",
};

pub(crate) const ANIME_FRANCHISE: Question<'static> = Question {
    name: "animeFranchise",
    at: &["anime", "franchise"],
    maybe: false,
    change: false,
    text: "query animeFranchise($id:ID!$lang:Lang=EN){anime(id:$id){franchise{...FranchiseEntry}}}fragment FranchiseEntry on FranchiseEntry{current anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}",
};

pub(crate) const SIMILAR_ANIME: Question<'static> = Question {
    name: "similarAnime",
    at: &["anime", "similar"],
    maybe: false,
    change: false,
    text: "query similarAnime($id:ID!$lang:Lang=EN){anime(id:$id){similar{...AnimeCard}}}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}",
};

pub(crate) const EPISODE_FRAMES: Question<'static> = Question {
    name: "episodeFrames",
    at: &["anime", "episodeFrames"],
    maybe: false,
    change: false,
    text: "query episodeFrames($id:ID!){anime(id:$id){episodeFrames{...EpisodeFrames}}}fragment EpisodeFrames on EpisodeFrames{episode frames}",
};

pub(crate) const CHARACTER: Question<'static> = Question {
    name: "character",
    at: &["character"],
    maybe: false,
    change: false,
    text: "query character($id:ID!$lang:Lang=EN){character(id:$id){...Character}}fragment Character on Character{...CharacterCard animeCount voices{...Voice}}fragment CharacterCard on Character{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}fragment Voice on Voice{language person{...PersonCard}}fragment PersonCard on Person{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}",
};

pub(crate) const CHARACTER_ANIME: Question<'static> = Question {
    name: "characterAnime",
    at: &["character", "animes"],
    maybe: false,
    change: false,
    text: "query characterAnime($id:ID!$first:Int=30$after:String$lang:Lang=EN){character(id:$id){animes(first:$first after:$after){nodes{...Appearance}next}}}fragment Appearance on Appearance{roles anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}",
};

pub(crate) const PERSON: Question<'static> = Question {
    name: "person",
    at: &["person"],
    maybe: false,
    change: false,
    text: "query person($id:ID!$lang:Lang=EN){person(id:$id){...Person}}fragment Person on Person{...PersonCard nativeName website voiceActor mangaka producer animeCount roleCount}fragment PersonCard on Person{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}",
};

pub(crate) const PERSON_ANIME: Question<'static> = Question {
    name: "personAnime",
    at: &["person", "animes"],
    maybe: false,
    change: false,
    text: "query personAnime($id:ID!$first:Int=30$after:String$lang:Lang=EN){person(id:$id){animes(first:$first after:$after){nodes{...Appearance}next}}}fragment Appearance on Appearance{roles anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}",
};

pub(crate) const PERSON_ROLES: Question<'static> = Question {
    name: "personRoles",
    at: &["person", "roles"],
    maybe: false,
    change: false,
    text: "query personRoles($id:ID!$first:Int=30$after:String$lang:Lang=EN){person(id:$id){roles(first:$first after:$after){nodes{...VoicedRole}next}}}fragment VoicedRole on VoicedRole{character{...CharacterCard}anime{...AnimeCard}}fragment CharacterCard on Character{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}",
};

pub(crate) const VIEWER: Question<'static> = Question {
    name: "viewer",
    at: &["viewer", "user"],
    maybe: false,
    change: false,
    text: "query viewer($lang:Lang=EN){viewer{user{...User}}}fragment User on User{...UserCard otherNames banner bio about joinedAt followerCount followingCount followedByViewer followsViewer counts{...UserCounts}pinned{...AnimeCard}links{...ProfileLink}}fragment UserCard on User{id nickname url avatar verified}fragment UserCounts on UserCounts{animes episodes}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment ProfileLink on ProfileLink{service address label}",
};

pub(crate) const VIEWER_EMAIL: Question<'static> = Question {
    name: "viewerEmail",
    at: &["viewer"],
    maybe: false,
    change: false,
    text: "query viewerEmail{viewer{...ViewerEmail}}fragment ViewerEmail on Viewer{email emailVerified}",
};

pub(crate) const VIEWER_LISTS: Question<'static> = Question {
    name: "viewerLists",
    at: &["viewer", "lists"],
    maybe: false,
    change: false,
    text: "query viewerLists{viewer{lists{...AnimeListCard}}}fragment AnimeListCard on List{id code url name status color cover posters public size}",
};

pub(crate) const VIEWER_SAVED_LISTS: Question<'static> = Question {
    name: "viewerSavedLists",
    at: &["viewer", "savedLists"],
    maybe: false,
    change: false,
    text: "query viewerSavedLists{viewer{savedLists{...AnimeListCard}}}fragment AnimeListCard on List{id code url name status color cover posters public size}",
};

pub(crate) const VIEWER_ANIME: Question<'static> = Question {
    name: "viewerAnime",
    at: &["viewer", "animes"],
    maybe: false,
    change: false,
    text: "query viewerAnime($status:WatchStatus$first:Int=30$after:String$lang:Lang=EN){viewer{animes(status:$status first:$first after:$after){nodes{...Entry}next}}}fragment Entry on Entry{status episode score rewatching updatedAt anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}",
};

pub(crate) const VIEWER_ENTRY: Question<'static> = Question {
    name: "viewerEntry",
    at: &["viewer", "anime"],
    maybe: true,
    change: false,
    text: "query viewerEntry($animeId:ID!$lang:Lang=EN){viewer{anime(id:$animeId){...Entry}}}fragment Entry on Entry{status episode score rewatching updatedAt anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}",
};

pub(crate) const VIEWER_POSTS: Question<'static> = Question {
    name: "viewerPosts",
    at: &["viewer", "posts"],
    maybe: false,
    change: false,
    text: "query viewerPosts($first:Int=30$after:String$lang:Lang=EN){viewer{posts(first:$first after:$after){nodes{...Post}next}}}fragment Post on Post{id text episode createdAt likes score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}fragment UserCard on User{id nickname url avatar verified}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on Attachment{kind url name bytes mime width height durationMs}",
};

pub(crate) const VIEWER_FEED: Question<'static> = Question {
    name: "viewerFeed",
    at: &["viewer", "feed"],
    maybe: false,
    change: false,
    text: "query viewerFeed($first:Int=30$after:String$lang:Lang=EN){viewer{feed(first:$first after:$after){nodes{...Post}next}}}fragment Post on Post{id text episode createdAt likes score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}fragment UserCard on User{id nickname url avatar verified}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on Attachment{kind url name bytes mime width height durationMs}",
};

pub(crate) const VIEWER_VOTE: Question<'static> = Question {
    name: "viewerVote",
    at: &["post", "viewerVote"],
    maybe: false,
    change: false,
    text: "query viewerVote($postId:ID!){post(id:$postId){viewerVote}}",
};

pub(crate) const SET_STATUS: Question<'static> = Question {
    name: "setStatus",
    at: &["setStatus"],
    maybe: false,
    change: true,
    text: "mutation setStatus($animeId:ID!$status:WatchStatus$lang:Lang=EN){setStatus(animeId:$animeId status:$status){...Entry}}fragment Entry on Entry{status episode score rewatching updatedAt anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}",
};

pub(crate) const SET_PROGRESS: Question<'static> = Question {
    name: "setProgress",
    at: &["setProgress"],
    maybe: false,
    change: true,
    text: "mutation setProgress($animeId:ID!$episode:Int!$rewatching:Boolean$lang:Lang=EN){setProgress(animeId:$animeId episode:$episode rewatching:$rewatching){...Entry}}fragment Entry on Entry{status episode score rewatching updatedAt anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}",
};

pub(crate) const RATE: Question<'static> = Question {
    name: "rate",
    at: &["rate"],
    maybe: false,
    change: true,
    text: "mutation rate($animeId:ID!$score:Int$lang:Lang=EN){rate(animeId:$animeId score:$score){...Entry}}fragment Entry on Entry{status episode score rewatching updatedAt anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}",
};

pub(crate) const LIST: Question<'static> = Question {
    name: "list",
    at: &["list"],
    maybe: false,
    change: false,
    text: "query list($code:String!){list(code:$code){...AnimeList}}fragment AnimeList on List{...AnimeListCard about createdAt updatedAt saves genres commentCount owner{...UserCard}rights{...ListRights}groups{...ListGroup}}fragment AnimeListCard on List{id code url name status color cover posters public size}fragment UserCard on User{id nickname url avatar verified}fragment ListRights on ListRights{owner member add remove arrange edit}fragment ListGroup on ListGroup{id name position}",
};

pub(crate) const LIST_ITEMS: Question<'static> = Question {
    name: "listItems",
    at: &["list", "items"],
    maybe: false,
    change: false,
    text: "query listItems($code:String!$sort:ListSort=ARRANGED$text:String$first:Int=30$after:String$lang:Lang=EN){list(code:$code){items(sort:$sort text:$text first:$first after:$after){nodes{...ListItem}next}}}fragment ListItem on ListItem{position groupId note addedAt anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}",
};

pub(crate) const LIST_COMMENTS: Question<'static> = Question {
    name: "listComments",
    at: &["list", "comments"],
    maybe: false,
    change: false,
    text: "query listComments($code:String!$first:Int=30$after:String$lang:Lang=EN){list(code:$code){comments(first:$first after:$after){nodes{...Post}next}}}fragment Post on Post{id text episode createdAt likes score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}fragment UserCard on User{id nickname url avatar verified}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on Attachment{kind url name bytes mime width height durationMs}",
};

pub(crate) const CREATE_LIST: Question<'static> = Question {
    name: "createList",
    at: &["createList"],
    maybe: false,
    change: true,
    text: "mutation createList($name:String$status:WatchStatus$color:String){createList(input:{name:$name status:$status color:$color}){...AnimeList}}fragment AnimeList on List{...AnimeListCard about createdAt updatedAt saves genres commentCount owner{...UserCard}rights{...ListRights}groups{...ListGroup}}fragment AnimeListCard on List{id code url name status color cover posters public size}fragment UserCard on User{id nickname url avatar verified}fragment ListRights on ListRights{owner member add remove arrange edit}fragment ListGroup on ListGroup{id name position}",
};

pub(crate) const UPDATE_LIST: Question<'static> = Question {
    name: "updateList",
    at: &["updateList"],
    maybe: false,
    change: true,
    text: "mutation updateList($id:ID!$name:String$about:String$color:String$public:Boolean){updateList(id:$id input:{name:$name about:$about color:$color public:$public}){...AnimeList}}fragment AnimeList on List{...AnimeListCard about createdAt updatedAt saves genres commentCount owner{...UserCard}rights{...ListRights}groups{...ListGroup}}fragment AnimeListCard on List{id code url name status color cover posters public size}fragment UserCard on User{id nickname url avatar verified}fragment ListRights on ListRights{owner member add remove arrange edit}fragment ListGroup on ListGroup{id name position}",
};

pub(crate) const DELETE_LIST: Question<'static> = Question {
    name: "deleteList",
    at: &["deleteList"],
    maybe: false,
    change: true,
    text: "mutation deleteList($id:ID!){deleteList(id:$id)}",
};

pub(crate) const ADD_TO_LIST: Question<'static> = Question {
    name: "addToList",
    at: &["addToList"],
    maybe: false,
    change: true,
    text: "mutation addToList($listId:ID!$animeId:ID!$note:String){addToList(listId:$listId animeId:$animeId note:$note){...AnimeList}}fragment AnimeList on List{...AnimeListCard about createdAt updatedAt saves genres commentCount owner{...UserCard}rights{...ListRights}groups{...ListGroup}}fragment AnimeListCard on List{id code url name status color cover posters public size}fragment UserCard on User{id nickname url avatar verified}fragment ListRights on ListRights{owner member add remove arrange edit}fragment ListGroup on ListGroup{id name position}",
};

pub(crate) const REMOVE_FROM_LIST: Question<'static> = Question {
    name: "removeFromList",
    at: &["removeFromList"],
    maybe: false,
    change: true,
    text: "mutation removeFromList($listId:ID!$animeId:ID!){removeFromList(listId:$listId animeId:$animeId){...AnimeList}}fragment AnimeList on List{...AnimeListCard about createdAt updatedAt saves genres commentCount owner{...UserCard}rights{...ListRights}groups{...ListGroup}}fragment AnimeListCard on List{id code url name status color cover posters public size}fragment UserCard on User{id nickname url avatar verified}fragment ListRights on ListRights{owner member add remove arrange edit}fragment ListGroup on ListGroup{id name position}",
};

pub(crate) const SAVE_LIST: Question<'static> = Question {
    name: "saveList",
    at: &["saveList"],
    maybe: false,
    change: true,
    text: "mutation saveList($listId:ID!){saveList(listId:$listId){...AnimeList}}fragment AnimeList on List{...AnimeListCard about createdAt updatedAt saves genres commentCount owner{...UserCard}rights{...ListRights}groups{...ListGroup}}fragment AnimeListCard on List{id code url name status color cover posters public size}fragment UserCard on User{id nickname url avatar verified}fragment ListRights on ListRights{owner member add remove arrange edit}fragment ListGroup on ListGroup{id name position}",
};

pub(crate) const UNSAVE_LIST: Question<'static> = Question {
    name: "unsaveList",
    at: &["unsaveList"],
    maybe: false,
    change: true,
    text: "mutation unsaveList($listId:ID!){unsaveList(listId:$listId){...AnimeList}}fragment AnimeList on List{...AnimeListCard about createdAt updatedAt saves genres commentCount owner{...UserCard}rights{...ListRights}groups{...ListGroup}}fragment AnimeListCard on List{id code url name status color cover posters public size}fragment UserCard on User{id nickname url avatar verified}fragment ListRights on ListRights{owner member add remove arrange edit}fragment ListGroup on ListGroup{id name position}",
};

pub(crate) const COMMENT_ON_LIST: Question<'static> = Question {
    name: "commentOnList",
    at: &["commentOnList"],
    maybe: false,
    change: true,
    text: "mutation commentOnList($listId:ID!$text:String!$animeId:ID$lang:Lang=EN){commentOnList(listId:$listId text:$text animeId:$animeId){...Post}}fragment Post on Post{id text episode createdAt likes score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}fragment UserCard on User{id nickname url avatar verified}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on Attachment{kind url name bytes mime width height durationMs}",
};

pub(crate) const USER: Question<'static> = Question {
    name: "user",
    at: &["user"],
    maybe: false,
    change: false,
    text: "query user($nickname:String!$lang:Lang=EN){user(nickname:$nickname){...User}}fragment User on User{...UserCard otherNames banner bio about joinedAt followerCount followingCount followedByViewer followsViewer counts{...UserCounts}pinned{...AnimeCard}links{...ProfileLink}}fragment UserCard on User{id nickname url avatar verified}fragment UserCounts on UserCounts{animes episodes}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment ProfileLink on ProfileLink{service address label}",
};

pub(crate) const SEARCH_USERS: Question<'static> = Question {
    name: "searchUsers",
    at: &["search", "users"],
    maybe: false,
    change: false,
    text: "query searchUsers($text:String!$first:Int=4){search(text:$text){users(first:$first){...UserCard}}}fragment UserCard on User{id nickname url avatar verified}",
};

pub(crate) const USER_STATS: Question<'static> = Question {
    name: "userStats",
    at: &["user", "stats"],
    maybe: true,
    change: false,
    text: "query userStats($nickname:String!){user(nickname:$nickname){stats{...ListStats}}}fragment ListStats on ListStats{planned watching rewatching paused done dropped episodes minutes rated averageScore}",
};

pub(crate) const USER_LISTS: Question<'static> = Question {
    name: "userLists",
    at: &["user", "lists"],
    maybe: false,
    change: false,
    text: "query userLists($nickname:String!$first:Int=30$after:String){user(nickname:$nickname){lists(first:$first after:$after){nodes{...AnimeListCard}next}}}fragment AnimeListCard on List{id code url name status color cover posters public size}",
};

pub(crate) const USER_FOLLOWERS: Question<'static> = Question {
    name: "userFollowers",
    at: &["user", "followers"],
    maybe: false,
    change: false,
    text: "query userFollowers($nickname:String!$first:Int=30$after:String){user(nickname:$nickname){followers(first:$first after:$after){nodes{...UserCard}next}}}fragment UserCard on User{id nickname url avatar verified}",
};

pub(crate) const USER_FOLLOWING: Question<'static> = Question {
    name: "userFollowing",
    at: &["user", "following"],
    maybe: false,
    change: false,
    text: "query userFollowing($nickname:String!$first:Int=30$after:String){user(nickname:$nickname){following(first:$first after:$after){nodes{...UserCard}next}}}fragment UserCard on User{id nickname url avatar verified}",
};

pub(crate) const POSTS: Question<'static> = Question {
    name: "posts",
    at: &["posts"],
    maybe: false,
    change: false,
    text: "query posts($author:String$animeId:ID$first:Int=30$after:String$lang:Lang=EN){posts(author:$author animeId:$animeId first:$first after:$after){nodes{...Post}next}}fragment Post on Post{id text episode createdAt likes score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}fragment UserCard on User{id nickname url avatar verified}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on Attachment{kind url name bytes mime width height durationMs}",
};

pub(crate) const POST: Question<'static> = Question {
    name: "post",
    at: &["post"],
    maybe: false,
    change: false,
    text: "query post($id:ID!$lang:Lang=EN){post(id:$id){...Post}}fragment Post on Post{id text episode createdAt likes score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}fragment UserCard on User{id nickname url avatar verified}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on Attachment{kind url name bytes mime width height durationMs}",
};

pub(crate) const REPLIES: Question<'static> = Question {
    name: "replies",
    at: &["replies"],
    maybe: false,
    change: false,
    text: "query replies($postId:ID!$first:Int=30$after:String$lang:Lang=EN){replies(postId:$postId first:$first after:$after){nodes{...Post}next}}fragment Post on Post{id text episode createdAt likes score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}fragment UserCard on User{id nickname url avatar verified}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on Attachment{kind url name bytes mime width height durationMs}",
};

pub(crate) const SEARCH_POSTS: Question<'static> = Question {
    name: "searchPosts",
    at: &["search", "posts"],
    maybe: false,
    change: false,
    text: "query searchPosts($text:String!$first:Int=3$lang:Lang=EN){search(text:$text){posts(first:$first){...Post}}}fragment Post on Post{id text episode createdAt likes score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}fragment UserCard on User{id nickname url avatar verified}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on Attachment{kind url name bytes mime width height durationMs}",
};

pub(crate) const CREATE_POST: Question<'static> = Question {
    name: "createPost",
    at: &["createPost"],
    maybe: false,
    change: true,
    text: "mutation createPost($text:String!$animeId:ID$episode:Int$replyTo:ID$lang:Lang=EN){createPost(input:{text:$text animeId:$animeId episode:$episode replyTo:$replyTo}){...Post}}fragment Post on Post{id text episode createdAt likes score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}fragment UserCard on User{id nickname url avatar verified}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on Attachment{kind url name bytes mime width height durationMs}",
};

pub(crate) const DELETE_POST: Question<'static> = Question {
    name: "deletePost",
    at: &["deletePost"],
    maybe: false,
    change: true,
    text: "mutation deletePost($id:ID!){deletePost(id:$id)}",
};

pub(crate) const VOTE: Question<'static> = Question {
    name: "vote",
    at: &["vote"],
    maybe: false,
    change: true,
    text: "mutation vote($postId:ID!$value:Int!){vote(postId:$postId value:$value)}",
};

pub(crate) const FOLLOW: Question<'static> = Question {
    name: "follow",
    at: &["follow"],
    maybe: false,
    change: true,
    text: "mutation follow($userId:ID!){follow(userId:$userId){...UserCard}}fragment UserCard on User{id nickname url avatar verified}",
};

pub(crate) const UNFOLLOW: Question<'static> = Question {
    name: "unfollow",
    at: &["unfollow"],
    maybe: false,
    change: true,
    text: "mutation unfollow($userId:ID!){unfollow(userId:$userId){...UserCard}}fragment UserCard on User{id nickname url avatar verified}",
};
