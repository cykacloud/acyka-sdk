"""Generated from the schema. Do not edit."""

from __future__ import annotations

from ._core import Question

anime = Question(
    name="anime",
    at=("anime",),
    text=(
        "query anime($id:ID$shikimoriId:Int$lang:Lang=EN){anime(id:$id shikimoriId:$shikimoriId){"
        "...Anime}}fragment Anime on Anime{...AnimeCard names{...AnimeNames}"
        "description(lang:$lang)airedFrom airedTo episodeMinutes ageRating "
        "genres(lang:$lang)studios screenshots}fragment AnimeCard on Anime{id shikimoriId url "
        "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
        "...Score}}fragment Score on Score{value acyka votes outside}fragment AnimeNames on "
        "AnimeNames{english romaji native russian synonyms}"
    ),
)

catalog = Question(
    name="catalog",
    at=("catalog",),
    text=(
        "query catalog($text:String$kinds:[AnimeKind!]$statuses:[AiringStatus!]$genres:[String!]$"
        "ageRatings:[AgeRating!]$minScore:Float$yearFrom:Int$yearTo:Int$hasPoster:Boolean$hideDon"
        "ghua:Boolean$hideCgi:Boolean$sort:AnimeSort=POPULAR$first:Int=30$after:String$lang:Lang="
        "EN){catalog(filter:{text:$text kinds:$kinds statuses:$statuses genres:$genres "
        "ageRatings:$ageRatings minScore:$minScore yearFrom:$yearFrom yearTo:$yearTo "
        "hasPoster:$hasPoster hideDonghua:$hideDonghua hideCgi:$hideCgi}sort:$sort first:$first "
        "after:$after){nodes{...AnimeCard}next}}fragment AnimeCard on Anime{id shikimoriId url "
        "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
        "...Score}}fragment Score on Score{value acyka votes outside}"
    ),
)

anime_count = Question(
    name="animeCount",
    at=("animeCount",),
    text=(
        "query animeCount($text:String$kinds:[AnimeKind!]$statuses:[AiringStatus!]$genres:[String"
        "!]$ageRatings:[AgeRating!]$minScore:Float$yearFrom:Int$yearTo:Int$hasPoster:Boolean$hide"
        "Donghua:Boolean$hideCgi:Boolean){animeCount(filter:{text:$text kinds:$kinds "
        "statuses:$statuses genres:$genres ageRatings:$ageRatings minScore:$minScore "
        "yearFrom:$yearFrom yearTo:$yearTo hasPoster:$hasPoster hideDonghua:$hideDonghua "
        "hideCgi:$hideCgi})}"
    ),
)

random_anime = Question(
    name="randomAnime",
    at=("randomAnime",),
    text=(
        "query randomAnime($lang:Lang=EN){randomAnime{...Anime}}fragment Anime on Anime{"
        "...AnimeCard names{...AnimeNames}description(lang:$lang)airedFrom airedTo episodeMinutes "
        "ageRating genres(lang:$lang)studios screenshots}fragment AnimeCard on Anime{id "
        "shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes "
        "adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment "
        "AnimeNames on AnimeNames{english romaji native russian synonyms}"
    ),
)

genres = Question(
    name="genres",
    at=("genres",),
    text=(
        "query genres($lang:Lang=EN){genres(lang:$lang)}"
    ),
)

schedule = Question(
    name="schedule",
    at=("schedule",),
    text=(
        "query schedule($lang:Lang=EN){schedule{...Airing}}fragment Airing on Airing{episode date "
        "at aired available anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url "
        "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
        "...Score}}fragment Score on Score{value acyka votes outside}"
    ),
)

search = Question(
    name="search",
    at=("search",),
    text=(
        "query search($text:String!$lang:Lang=EN){search(text:$text){...SearchResult}}fragment "
        "SearchResult on SearchResult{text animes{...AnimeCard}characters{...CharacterCard}people{"
        "...PersonCard}}fragment AnimeCard on Anime{id shikimoriId url "
        "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
        "...Score}}fragment Score on Score{value acyka votes outside}fragment CharacterCard on "
        "Character{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}fragment "
        "PersonCard on Person{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}"
    ),
)

anime_characters = Question(
    name="animeCharacters",
    at=("anime", "characters",),
    text=(
        "query animeCharacters($id:ID!$first:Int=30$after:String$lang:Lang=EN){anime(id:$id){"
        "characters(first:$first after:$after){nodes{...CharacterCredit}next}}}fragment "
        "CharacterCredit on CharacterCredit{main roles character{...CharacterCard}voices{...Voice}"
        "}fragment CharacterCard on Character{id shikimoriId url "
        "name(lang:$lang)originalName(lang:$lang)poster}fragment Voice on Voice{language person{"
        "...PersonCard}}fragment PersonCard on Person{id shikimoriId url "
        "name(lang:$lang)originalName(lang:$lang)poster}"
    ),
)

anime_staff = Question(
    name="animeStaff",
    at=("anime", "staff",),
    text=(
        "query animeStaff($id:ID!$first:Int=30$after:String$lang:Lang=EN){anime(id:$id){"
        "staff(first:$first after:$after){nodes{...StaffCredit}next}}}fragment StaffCredit on "
        "StaffCredit{roles person{...PersonCard}}fragment PersonCard on Person{id shikimoriId url "
        "name(lang:$lang)originalName(lang:$lang)poster}"
    ),
)

anime_franchise = Question(
    name="animeFranchise",
    at=("anime", "franchise",),
    text=(
        "query animeFranchise($id:ID!$lang:Lang=EN){anime(id:$id){franchise{...FranchiseEntry}}}"
        "fragment FranchiseEntry on FranchiseEntry{current anime{...AnimeCard}}fragment AnimeCard "
        "on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status "
        "year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}"
    ),
)

similar_anime = Question(
    name="similarAnime",
    at=("anime", "similar",),
    text=(
        "query similarAnime($id:ID!$lang:Lang=EN){anime(id:$id){similar{...AnimeCard}}}fragment "
        "AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster "
        "kind status year episodes adult score{...Score}}fragment Score on Score{value acyka "
        "votes outside}"
    ),
)

episode_frames = Question(
    name="episodeFrames",
    at=("anime", "episodeFrames",),
    text=(
        "query episodeFrames($id:ID!){anime(id:$id){episodeFrames{...EpisodeFrames}}}fragment "
        "EpisodeFrames on EpisodeFrames{episode frames}"
    ),
)

character = Question(
    name="character",
    at=("character",),
    text=(
        "query character($id:ID!$lang:Lang=EN){character(id:$id){...Character}}fragment Character "
        "on Character{...CharacterCard animeCount voices{...Voice}}fragment CharacterCard on "
        "Character{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}fragment "
        "Voice on Voice{language person{...PersonCard}}fragment PersonCard on Person{id "
        "shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}"
    ),
)

character_anime = Question(
    name="characterAnime",
    at=("character", "animes",),
    text=(
        "query characterAnime($id:ID!$first:Int=30$after:String$lang:Lang=EN){character(id:$id){"
        "animes(first:$first after:$after){nodes{...Appearance}next}}}fragment Appearance on "
        "Appearance{roles anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url "
        "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
        "...Score}}fragment Score on Score{value acyka votes outside}"
    ),
)

person = Question(
    name="person",
    at=("person",),
    text=(
        "query person($id:ID!$lang:Lang=EN){person(id:$id){...Person}}fragment Person on Person{"
        "...PersonCard nativeName website voiceActor mangaka producer animeCount roleCount}"
        "fragment PersonCard on Person{id shikimoriId url "
        "name(lang:$lang)originalName(lang:$lang)poster}"
    ),
)

person_anime = Question(
    name="personAnime",
    at=("person", "animes",),
    text=(
        "query personAnime($id:ID!$first:Int=30$after:String$lang:Lang=EN){person(id:$id){"
        "animes(first:$first after:$after){nodes{...Appearance}next}}}fragment Appearance on "
        "Appearance{roles anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url "
        "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
        "...Score}}fragment Score on Score{value acyka votes outside}"
    ),
)

person_roles = Question(
    name="personRoles",
    at=("person", "roles",),
    text=(
        "query personRoles($id:ID!$first:Int=30$after:String$lang:Lang=EN){person(id:$id){"
        "roles(first:$first after:$after){nodes{...VoicedRole}next}}}fragment VoicedRole on "
        "VoicedRole{character{...CharacterCard}anime{...AnimeCard}}fragment CharacterCard on "
        "Character{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}fragment "
        "AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster "
        "kind status year episodes adult score{...Score}}fragment Score on Score{value acyka "
        "votes outside}"
    ),
)

viewer = Question(
    name="viewer",
    at=("viewer", "user",),
    text=(
        "query viewer($lang:Lang=EN){viewer{user{...User}}}fragment User on User{...UserCard "
        "otherNames banner bio about joinedAt followerCount followingCount followedByViewer "
        "followsViewer counts{...UserCounts}pinned{...AnimeCard}links{...ProfileLink}}fragment "
        "UserCard on User{id nickname url avatar verified}fragment UserCounts on UserCounts{"
        "animes episodes}fragment AnimeCard on Anime{id shikimoriId url "
        "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
        "...Score}}fragment Score on Score{value acyka votes outside}fragment ProfileLink on "
        "ProfileLink{service address label}"
    ),
)

viewer_email = Question(
    name="viewerEmail",
    at=("viewer",),
    text=(
        "query viewerEmail{viewer{...ViewerEmail}}fragment ViewerEmail on Viewer{email "
        "emailVerified}"
    ),
)

viewer_lists = Question(
    name="viewerLists",
    at=("viewer", "lists",),
    text=(
        "query viewerLists{viewer{lists{...AnimeListCard}}}fragment AnimeListCard on List{id code "
        "url name status color cover posters public size}"
    ),
)

viewer_saved_lists = Question(
    name="viewerSavedLists",
    at=("viewer", "savedLists",),
    text=(
        "query viewerSavedLists{viewer{savedLists{...AnimeListCard}}}fragment AnimeListCard on "
        "List{id code url name status color cover posters public size}"
    ),
)

viewer_anime = Question(
    name="viewerAnime",
    at=("viewer", "animes",),
    text=(
        "query viewerAnime($status:WatchStatus$first:Int=30$after:String$lang:Lang=EN){viewer{"
        "animes(status:$status first:$first after:$after){nodes{...Entry}next}}}fragment Entry on "
        "Entry{status episode score rewatching updatedAt anime{...AnimeCard}}fragment AnimeCard "
        "on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status "
        "year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}"
    ),
)

viewer_entry = Question(
    name="viewerEntry",
    at=("viewer", "anime",),
    maybe=True,
    text=(
        "query viewerEntry($animeId:ID!$lang:Lang=EN){viewer{anime(id:$animeId){...Entry}}}"
        "fragment Entry on Entry{status episode score rewatching updatedAt anime{...AnimeCard}}"
        "fragment AnimeCard on Anime{id shikimoriId url "
        "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
        "...Score}}fragment Score on Score{value acyka votes outside}"
    ),
)

viewer_posts = Question(
    name="viewerPosts",
    at=("viewer", "posts",),
    text=(
        "query viewerPosts($first:Int=30$after:String$lang:Lang=EN){viewer{posts(first:$first "
        "after:$after){nodes{...Post}next}}}fragment Post on Post{id text episode createdAt likes "
        "score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}"
        "fragment UserCard on User{id nickname url avatar verified}fragment AnimeCard on Anime{id "
        "shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes "
        "adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment "
        "Attachment on Attachment{kind url name bytes mime width height durationMs}"
    ),
)

viewer_feed = Question(
    name="viewerFeed",
    at=("viewer", "feed",),
    text=(
        "query viewerFeed($first:Int=30$after:String$lang:Lang=EN){viewer{feed(first:$first "
        "after:$after){nodes{...Post}next}}}fragment Post on Post{id text episode createdAt likes "
        "score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}"
        "fragment UserCard on User{id nickname url avatar verified}fragment AnimeCard on Anime{id "
        "shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes "
        "adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment "
        "Attachment on Attachment{kind url name bytes mime width height durationMs}"
    ),
)

viewer_vote = Question(
    name="viewerVote",
    at=("post", "viewerVote",),
    text=(
        "query viewerVote($postId:ID!){post(id:$postId){viewerVote}}"
    ),
)

set_status = Question(
    name="setStatus",
    at=("setStatus",),
    change=True,
    written=("status",),
    text=(
        "mutation setStatus($animeId:ID!$status:WatchStatus$lang:Lang=EN){"
        "setStatus(animeId:$animeId status:$status){...Entry}}fragment Entry on Entry{status "
        "episode score rewatching updatedAt anime{...AnimeCard}}fragment AnimeCard on Anime{id "
        "shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes "
        "adult score{...Score}}fragment Score on Score{value acyka votes outside}"
    ),
)

set_progress = Question(
    name="setProgress",
    at=("setProgress",),
    change=True,
    text=(
        "mutation setProgress($animeId:ID!$episode:Int!$rewatching:Boolean$lang:Lang=EN){"
        "setProgress(animeId:$animeId episode:$episode rewatching:$rewatching){...Entry}}fragment "
        "Entry on Entry{status episode score rewatching updatedAt anime{...AnimeCard}}fragment "
        "AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster "
        "kind status year episodes adult score{...Score}}fragment Score on Score{value acyka "
        "votes outside}"
    ),
)

rate = Question(
    name="rate",
    at=("rate",),
    change=True,
    written=("score",),
    text=(
        "mutation rate($animeId:ID!$score:Int$lang:Lang=EN){rate(animeId:$animeId score:$score){"
        "...Entry}}fragment Entry on Entry{status episode score rewatching updatedAt anime{"
        "...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url "
        "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
        "...Score}}fragment Score on Score{value acyka votes outside}"
    ),
)

list = Question(
    name="list",
    at=("list",),
    text=(
        "query list($code:String!){list(code:$code){...AnimeList}}fragment AnimeList on List{"
        "...AnimeListCard about createdAt updatedAt saves genres commentCount owner{...UserCard}"
        "rights{...ListRights}groups{...ListGroup}}fragment AnimeListCard on List{id code url "
        "name status color cover posters public size}fragment UserCard on User{id nickname url "
        "avatar verified}fragment ListRights on ListRights{owner member add remove arrange edit}"
        "fragment ListGroup on ListGroup{id name position}"
    ),
)

list_items = Question(
    name="listItems",
    at=("list", "items",),
    text=(
        "query listItems($code:String!$sort:ListSort=ARRANGED$text:String$first:Int=30$after:Stri"
        "ng$lang:Lang=EN){list(code:$code){items(sort:$sort text:$text first:$first after:$after){"
        "nodes{...ListItem}next}}}fragment ListItem on ListItem{position groupId note addedAt "
        "anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url "
        "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
        "...Score}}fragment Score on Score{value acyka votes outside}"
    ),
)

list_comments = Question(
    name="listComments",
    at=("list", "comments",),
    text=(
        "query listComments($code:String!$first:Int=30$after:String$lang:Lang=EN){"
        "list(code:$code){comments(first:$first after:$after){nodes{...Post}next}}}fragment Post "
        "on Post{id text episode createdAt likes score replyTo replies author{...UserCard}anime{"
        "...AnimeCard}attachments{...Attachment}}fragment UserCard on User{id nickname url avatar "
        "verified}fragment AnimeCard on Anime{id shikimoriId url "
        "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
        "...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on "
        "Attachment{kind url name bytes mime width height durationMs}"
    ),
)

create_list = Question(
    name="createList",
    at=("createList",),
    change=True,
    text=(
        "mutation createList($name:String$status:WatchStatus$color:String){createList(input:{"
        "name:$name status:$status color:$color}){...AnimeList}}fragment AnimeList on List{"
        "...AnimeListCard about createdAt updatedAt saves genres commentCount owner{...UserCard}"
        "rights{...ListRights}groups{...ListGroup}}fragment AnimeListCard on List{id code url "
        "name status color cover posters public size}fragment UserCard on User{id nickname url "
        "avatar verified}fragment ListRights on ListRights{owner member add remove arrange edit}"
        "fragment ListGroup on ListGroup{id name position}"
    ),
)

update_list = Question(
    name="updateList",
    at=("updateList",),
    change=True,
    text=(
        "mutation updateList($id:ID!$name:String$about:String$color:String$public:Boolean){"
        "updateList(id:$id input:{name:$name about:$about color:$color public:$public}){"
        "...AnimeList}}fragment AnimeList on List{...AnimeListCard about createdAt updatedAt "
        "saves genres commentCount owner{...UserCard}rights{...ListRights}groups{...ListGroup}}"
        "fragment AnimeListCard on List{id code url name status color cover posters public size}"
        "fragment UserCard on User{id nickname url avatar verified}fragment ListRights on "
        "ListRights{owner member add remove arrange edit}fragment ListGroup on ListGroup{id name "
        "position}"
    ),
)

delete_list = Question(
    name="deleteList",
    at=("deleteList",),
    change=True,
    text=(
        "mutation deleteList($id:ID!){deleteList(id:$id)}"
    ),
)

add_to_list = Question(
    name="addToList",
    at=("addToList",),
    change=True,
    text=(
        "mutation addToList($listId:ID!$animeId:ID!$note:String){addToList(listId:$listId "
        "animeId:$animeId note:$note){...AnimeList}}fragment AnimeList on List{...AnimeListCard "
        "about createdAt updatedAt saves genres commentCount owner{...UserCard}rights{"
        "...ListRights}groups{...ListGroup}}fragment AnimeListCard on List{id code url name "
        "status color cover posters public size}fragment UserCard on User{id nickname url avatar "
        "verified}fragment ListRights on ListRights{owner member add remove arrange edit}fragment "
        "ListGroup on ListGroup{id name position}"
    ),
)

remove_from_list = Question(
    name="removeFromList",
    at=("removeFromList",),
    change=True,
    text=(
        "mutation removeFromList($listId:ID!$animeId:ID!){removeFromList(listId:$listId "
        "animeId:$animeId){...AnimeList}}fragment AnimeList on List{...AnimeListCard about "
        "createdAt updatedAt saves genres commentCount owner{...UserCard}rights{...ListRights}"
        "groups{...ListGroup}}fragment AnimeListCard on List{id code url name status color cover "
        "posters public size}fragment UserCard on User{id nickname url avatar verified}fragment "
        "ListRights on ListRights{owner member add remove arrange edit}fragment ListGroup on "
        "ListGroup{id name position}"
    ),
)

save_list = Question(
    name="saveList",
    at=("saveList",),
    change=True,
    text=(
        "mutation saveList($listId:ID!){saveList(listId:$listId){...AnimeList}}fragment AnimeList "
        "on List{...AnimeListCard about createdAt updatedAt saves genres commentCount owner{"
        "...UserCard}rights{...ListRights}groups{...ListGroup}}fragment AnimeListCard on List{id "
        "code url name status color cover posters public size}fragment UserCard on User{id "
        "nickname url avatar verified}fragment ListRights on ListRights{owner member add remove "
        "arrange edit}fragment ListGroup on ListGroup{id name position}"
    ),
)

unsave_list = Question(
    name="unsaveList",
    at=("unsaveList",),
    change=True,
    text=(
        "mutation unsaveList($listId:ID!){unsaveList(listId:$listId){...AnimeList}}fragment "
        "AnimeList on List{...AnimeListCard about createdAt updatedAt saves genres commentCount "
        "owner{...UserCard}rights{...ListRights}groups{...ListGroup}}fragment AnimeListCard on "
        "List{id code url name status color cover posters public size}fragment UserCard on User{"
        "id nickname url avatar verified}fragment ListRights on ListRights{owner member add "
        "remove arrange edit}fragment ListGroup on ListGroup{id name position}"
    ),
)

comment_on_list = Question(
    name="commentOnList",
    at=("commentOnList",),
    change=True,
    text=(
        "mutation commentOnList($listId:ID!$text:String!$animeId:ID$lang:Lang=EN){"
        "commentOnList(listId:$listId text:$text animeId:$animeId){...Post}}fragment Post on Post{"
        "id text episode createdAt likes score replyTo replies author{...UserCard}anime{"
        "...AnimeCard}attachments{...Attachment}}fragment UserCard on User{id nickname url avatar "
        "verified}fragment AnimeCard on Anime{id shikimoriId url "
        "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
        "...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on "
        "Attachment{kind url name bytes mime width height durationMs}"
    ),
)

user = Question(
    name="user",
    at=("user",),
    text=(
        "query user($nickname:String!$lang:Lang=EN){user(nickname:$nickname){...User}}fragment "
        "User on User{...UserCard otherNames banner bio about joinedAt followerCount "
        "followingCount followedByViewer followsViewer counts{...UserCounts}pinned{...AnimeCard}"
        "links{...ProfileLink}}fragment UserCard on User{id nickname url avatar verified}fragment "
        "UserCounts on UserCounts{animes episodes}fragment AnimeCard on Anime{id shikimoriId url "
        "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
        "...Score}}fragment Score on Score{value acyka votes outside}fragment ProfileLink on "
        "ProfileLink{service address label}"
    ),
)

search_users = Question(
    name="searchUsers",
    at=("search", "users",),
    text=(
        "query searchUsers($text:String!$first:Int=4){search(text:$text){users(first:$first){"
        "...UserCard}}}fragment UserCard on User{id nickname url avatar verified}"
    ),
)

user_stats = Question(
    name="userStats",
    at=("user", "stats",),
    maybe=True,
    text=(
        "query userStats($nickname:String!){user(nickname:$nickname){stats{...ListStats}}}"
        "fragment ListStats on ListStats{planned watching rewatching paused done dropped episodes "
        "minutes rated averageScore}"
    ),
)

user_lists = Question(
    name="userLists",
    at=("user", "lists",),
    text=(
        "query userLists($nickname:String!$first:Int=30$after:String){user(nickname:$nickname){"
        "lists(first:$first after:$after){nodes{...AnimeListCard}next}}}fragment AnimeListCard on "
        "List{id code url name status color cover posters public size}"
    ),
)

user_followers = Question(
    name="userFollowers",
    at=("user", "followers",),
    text=(
        "query userFollowers($nickname:String!$first:Int=30$after:String){"
        "user(nickname:$nickname){followers(first:$first after:$after){nodes{...UserCard}next}}}"
        "fragment UserCard on User{id nickname url avatar verified}"
    ),
)

user_following = Question(
    name="userFollowing",
    at=("user", "following",),
    text=(
        "query userFollowing($nickname:String!$first:Int=30$after:String){"
        "user(nickname:$nickname){following(first:$first after:$after){nodes{...UserCard}next}}}"
        "fragment UserCard on User{id nickname url avatar verified}"
    ),
)

posts = Question(
    name="posts",
    at=("posts",),
    text=(
        "query posts($author:String$animeId:ID$first:Int=30$after:String$lang:Lang=EN){"
        "posts(author:$author animeId:$animeId first:$first after:$after){nodes{...Post}next}}"
        "fragment Post on Post{id text episode createdAt likes score replyTo replies author{"
        "...UserCard}anime{...AnimeCard}attachments{...Attachment}}fragment UserCard on User{id "
        "nickname url avatar verified}fragment AnimeCard on Anime{id shikimoriId url "
        "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
        "...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on "
        "Attachment{kind url name bytes mime width height durationMs}"
    ),
)

post = Question(
    name="post",
    at=("post",),
    text=(
        "query post($id:ID!$lang:Lang=EN){post(id:$id){...Post}}fragment Post on Post{id text "
        "episode createdAt likes score replyTo replies author{...UserCard}anime{...AnimeCard}"
        "attachments{...Attachment}}fragment UserCard on User{id nickname url avatar verified}"
        "fragment AnimeCard on Anime{id shikimoriId url "
        "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
        "...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on "
        "Attachment{kind url name bytes mime width height durationMs}"
    ),
)

replies = Question(
    name="replies",
    at=("replies",),
    text=(
        "query replies($postId:ID!$first:Int=30$after:String$lang:Lang=EN){replies(postId:$postId "
        "first:$first after:$after){nodes{...Post}next}}fragment Post on Post{id text episode "
        "createdAt likes score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{"
        "...Attachment}}fragment UserCard on User{id nickname url avatar verified}fragment "
        "AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster "
        "kind status year episodes adult score{...Score}}fragment Score on Score{value acyka "
        "votes outside}fragment Attachment on Attachment{kind url name bytes mime width height "
        "durationMs}"
    ),
)

search_posts = Question(
    name="searchPosts",
    at=("search", "posts",),
    text=(
        "query searchPosts($text:String!$first:Int=3$lang:Lang=EN){search(text:$text){"
        "posts(first:$first){...Post}}}fragment Post on Post{id text episode createdAt likes "
        "score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}"
        "fragment UserCard on User{id nickname url avatar verified}fragment AnimeCard on Anime{id "
        "shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes "
        "adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment "
        "Attachment on Attachment{kind url name bytes mime width height durationMs}"
    ),
)

create_post = Question(
    name="createPost",
    at=("createPost",),
    change=True,
    text=(
        "mutation createPost($text:String!$animeId:ID$episode:Int$replyTo:ID$lang:Lang=EN){"
        "createPost(input:{text:$text animeId:$animeId episode:$episode replyTo:$replyTo}){"
        "...Post}}fragment Post on Post{id text episode createdAt likes score replyTo replies "
        "author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}fragment UserCard on "
        "User{id nickname url avatar verified}fragment AnimeCard on Anime{id shikimoriId url "
        "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
        "...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on "
        "Attachment{kind url name bytes mime width height durationMs}"
    ),
)

delete_post = Question(
    name="deletePost",
    at=("deletePost",),
    change=True,
    text=(
        "mutation deletePost($id:ID!){deletePost(id:$id)}"
    ),
)

vote = Question(
    name="vote",
    at=("vote",),
    change=True,
    text=(
        "mutation vote($postId:ID!$value:Int!){vote(postId:$postId value:$value)}"
    ),
)

follow = Question(
    name="follow",
    at=("follow",),
    change=True,
    text=(
        "mutation follow($userId:ID!){follow(userId:$userId){...UserCard}}fragment UserCard on "
        "User{id nickname url avatar verified}"
    ),
)

unfollow = Question(
    name="unfollow",
    at=("unfollow",),
    change=True,
    text=(
        "mutation unfollow($userId:ID!){unfollow(userId:$userId){...UserCard}}fragment UserCard "
        "on User{id nickname url avatar verified}"
    ),
)
