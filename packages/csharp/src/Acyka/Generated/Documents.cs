// Generated from the schema. Do not edit.

namespace Acyka;

internal static class Documents
{
    internal static readonly Question Anime = new()
    {
        Name = "anime",
        At = ["anime"],
        Text = "query anime($id:ID$shikimoriId:Int$lang:Lang=EN){anime(id:$id shikimoriId:$shikimoriId){"
            + "...Anime}}fragment Anime on Anime{...AnimeCard names{...AnimeNames}"
            + "description(lang:$lang)airedFrom airedTo episodeMinutes ageRating "
            + "genres(lang:$lang)studios screenshots}fragment AnimeCard on Anime{id shikimoriId url "
            + "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
            + "...Score}}fragment Score on Score{value acyka votes outside}fragment AnimeNames on "
            + "AnimeNames{english romaji native russian synonyms}",
    };

    internal static readonly Question Catalog = new()
    {
        Name = "catalog",
        At = ["catalog"],
        Text = "query catalog($text:String$kinds:[AnimeKind!]$statuses:[AiringStatus!]$genres:[String!]$"
            + "ageRatings:[AgeRating!]$minScore:Float$yearFrom:Int$yearTo:Int$hasPoster:Boolean$hideDon"
            + "ghua:Boolean$hideCgi:Boolean$sort:AnimeSort=POPULAR$first:Int=30$after:String$lang:Lang="
            + "EN){catalog(filter:{text:$text kinds:$kinds statuses:$statuses genres:$genres "
            + "ageRatings:$ageRatings minScore:$minScore yearFrom:$yearFrom yearTo:$yearTo "
            + "hasPoster:$hasPoster hideDonghua:$hideDonghua hideCgi:$hideCgi}sort:$sort first:$first "
            + "after:$after){nodes{...AnimeCard}next}}fragment AnimeCard on Anime{id shikimoriId url "
            + "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
            + "...Score}}fragment Score on Score{value acyka votes outside}",
    };

    internal static readonly Question AnimeCount = new()
    {
        Name = "animeCount",
        At = ["animeCount"],
        Text = "query animeCount($text:String$kinds:[AnimeKind!]$statuses:[AiringStatus!]$genres:[String"
            + "!]$ageRatings:[AgeRating!]$minScore:Float$yearFrom:Int$yearTo:Int$hasPoster:Boolean$hide"
            + "Donghua:Boolean$hideCgi:Boolean){animeCount(filter:{text:$text kinds:$kinds "
            + "statuses:$statuses genres:$genres ageRatings:$ageRatings minScore:$minScore "
            + "yearFrom:$yearFrom yearTo:$yearTo hasPoster:$hasPoster hideDonghua:$hideDonghua "
            + "hideCgi:$hideCgi})}",
    };

    internal static readonly Question RandomAnime = new()
    {
        Name = "randomAnime",
        At = ["randomAnime"],
        Text = "query randomAnime($lang:Lang=EN){randomAnime{...Anime}}fragment Anime on Anime{"
            + "...AnimeCard names{...AnimeNames}description(lang:$lang)airedFrom airedTo episodeMinutes "
            + "ageRating genres(lang:$lang)studios screenshots}fragment AnimeCard on Anime{id "
            + "shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes "
            + "adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment "
            + "AnimeNames on AnimeNames{english romaji native russian synonyms}",
    };

    internal static readonly Question Genres = new()
    {
        Name = "genres",
        At = ["genres"],
        Text = "query genres($lang:Lang=EN){genres(lang:$lang)}",
    };

    internal static readonly Question Schedule = new()
    {
        Name = "schedule",
        At = ["schedule"],
        Text = "query schedule($lang:Lang=EN){schedule{...Airing}}fragment Airing on Airing{episode date "
            + "at aired available anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url "
            + "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
            + "...Score}}fragment Score on Score{value acyka votes outside}",
    };

    internal static readonly Question Search = new()
    {
        Name = "search",
        At = ["search"],
        Text = "query search($text:String!$lang:Lang=EN){search(text:$text){...SearchResult}}fragment "
            + "SearchResult on SearchResult{text animes{...AnimeCard}characters{...CharacterCard}people{"
            + "...PersonCard}}fragment AnimeCard on Anime{id shikimoriId url "
            + "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
            + "...Score}}fragment Score on Score{value acyka votes outside}fragment CharacterCard on "
            + "Character{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}fragment "
            + "PersonCard on Person{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}",
    };

    internal static readonly Question AnimeCharacters = new()
    {
        Name = "animeCharacters",
        At = ["anime", "characters"],
        Text = "query animeCharacters($id:ID!$first:Int=30$after:String$lang:Lang=EN){anime(id:$id){"
            + "characters(first:$first after:$after){nodes{...CharacterCredit}next}}}fragment "
            + "CharacterCredit on CharacterCredit{main roles character{...CharacterCard}voices{...Voice}"
            + "}fragment CharacterCard on Character{id shikimoriId url "
            + "name(lang:$lang)originalName(lang:$lang)poster}fragment Voice on Voice{language person{"
            + "...PersonCard}}fragment PersonCard on Person{id shikimoriId url "
            + "name(lang:$lang)originalName(lang:$lang)poster}",
    };

    internal static readonly Question AnimeStaff = new()
    {
        Name = "animeStaff",
        At = ["anime", "staff"],
        Text = "query animeStaff($id:ID!$first:Int=30$after:String$lang:Lang=EN){anime(id:$id){"
            + "staff(first:$first after:$after){nodes{...StaffCredit}next}}}fragment StaffCredit on "
            + "StaffCredit{roles person{...PersonCard}}fragment PersonCard on Person{id shikimoriId url "
            + "name(lang:$lang)originalName(lang:$lang)poster}",
    };

    internal static readonly Question AnimeFranchise = new()
    {
        Name = "animeFranchise",
        At = ["anime", "franchise"],
        Text = "query animeFranchise($id:ID!$lang:Lang=EN){anime(id:$id){franchise{...FranchiseEntry}}}"
            + "fragment FranchiseEntry on FranchiseEntry{current anime{...AnimeCard}}fragment AnimeCard "
            + "on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status "
            + "year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}",
    };

    internal static readonly Question SimilarAnime = new()
    {
        Name = "similarAnime",
        At = ["anime", "similar"],
        Text = "query similarAnime($id:ID!$lang:Lang=EN){anime(id:$id){similar{...AnimeCard}}}fragment "
            + "AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster "
            + "kind status year episodes adult score{...Score}}fragment Score on Score{value acyka "
            + "votes outside}",
    };

    internal static readonly Question EpisodeFrames = new()
    {
        Name = "episodeFrames",
        At = ["anime", "episodeFrames"],
        Text = "query episodeFrames($id:ID!){anime(id:$id){episodeFrames{...EpisodeFrames}}}fragment "
            + "EpisodeFrames on EpisodeFrames{episode frames}",
    };

    internal static readonly Question Character = new()
    {
        Name = "character",
        At = ["character"],
        Text = "query character($id:ID!$lang:Lang=EN){character(id:$id){...Character}}fragment Character "
            + "on Character{...CharacterCard animeCount voices{...Voice}}fragment CharacterCard on "
            + "Character{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}fragment "
            + "Voice on Voice{language person{...PersonCard}}fragment PersonCard on Person{id "
            + "shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}",
    };

    internal static readonly Question CharacterAnime = new()
    {
        Name = "characterAnime",
        At = ["character", "animes"],
        Text = "query characterAnime($id:ID!$first:Int=30$after:String$lang:Lang=EN){character(id:$id){"
            + "animes(first:$first after:$after){nodes{...Appearance}next}}}fragment Appearance on "
            + "Appearance{roles anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url "
            + "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
            + "...Score}}fragment Score on Score{value acyka votes outside}",
    };

    internal static readonly Question Person = new()
    {
        Name = "person",
        At = ["person"],
        Text = "query person($id:ID!$lang:Lang=EN){person(id:$id){...Person}}fragment Person on Person{"
            + "...PersonCard nativeName website voiceActor mangaka producer animeCount roleCount}"
            + "fragment PersonCard on Person{id shikimoriId url "
            + "name(lang:$lang)originalName(lang:$lang)poster}",
    };

    internal static readonly Question PersonAnime = new()
    {
        Name = "personAnime",
        At = ["person", "animes"],
        Text = "query personAnime($id:ID!$first:Int=30$after:String$lang:Lang=EN){person(id:$id){"
            + "animes(first:$first after:$after){nodes{...Appearance}next}}}fragment Appearance on "
            + "Appearance{roles anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url "
            + "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
            + "...Score}}fragment Score on Score{value acyka votes outside}",
    };

    internal static readonly Question PersonRoles = new()
    {
        Name = "personRoles",
        At = ["person", "roles"],
        Text = "query personRoles($id:ID!$first:Int=30$after:String$lang:Lang=EN){person(id:$id){"
            + "roles(first:$first after:$after){nodes{...VoicedRole}next}}}fragment VoicedRole on "
            + "VoicedRole{character{...CharacterCard}anime{...AnimeCard}}fragment CharacterCard on "
            + "Character{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}fragment "
            + "AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster "
            + "kind status year episodes adult score{...Score}}fragment Score on Score{value acyka "
            + "votes outside}",
    };

    internal static readonly Question Viewer = new()
    {
        Name = "viewer",
        At = ["viewer", "user"],
        Text = "query viewer($lang:Lang=EN){viewer{user{...User}}}fragment User on User{...UserCard "
            + "otherNames banner bio about joinedAt followerCount followingCount followedByViewer "
            + "followsViewer counts{...UserCounts}pinned{...AnimeCard}links{...ProfileLink}}fragment "
            + "UserCard on User{id nickname url avatar verified}fragment UserCounts on UserCounts{"
            + "animes episodes}fragment AnimeCard on Anime{id shikimoriId url "
            + "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
            + "...Score}}fragment Score on Score{value acyka votes outside}fragment ProfileLink on "
            + "ProfileLink{service address label}",
    };

    internal static readonly Question ViewerEmail = new()
    {
        Name = "viewerEmail",
        At = ["viewer"],
        Text = "query viewerEmail{viewer{...ViewerEmail}}fragment ViewerEmail on Viewer{email "
            + "emailVerified}",
    };

    internal static readonly Question ViewerLists = new()
    {
        Name = "viewerLists",
        At = ["viewer", "lists"],
        Text = "query viewerLists{viewer{lists{...AnimeListCard}}}fragment AnimeListCard on List{id code "
            + "url name status color cover posters public size}",
    };

    internal static readonly Question ViewerSavedLists = new()
    {
        Name = "viewerSavedLists",
        At = ["viewer", "savedLists"],
        Text = "query viewerSavedLists{viewer{savedLists{...AnimeListCard}}}fragment AnimeListCard on "
            + "List{id code url name status color cover posters public size}",
    };

    internal static readonly Question ViewerAnime = new()
    {
        Name = "viewerAnime",
        At = ["viewer", "animes"],
        Text = "query viewerAnime($status:WatchStatus$first:Int=30$after:String$lang:Lang=EN){viewer{"
            + "animes(status:$status first:$first after:$after){nodes{...Entry}next}}}fragment Entry on "
            + "Entry{status episode score rewatching updatedAt anime{...AnimeCard}}fragment AnimeCard "
            + "on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status "
            + "year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}",
    };

    internal static readonly Question ViewerEntry = new()
    {
        Name = "viewerEntry",
        At = ["viewer", "anime"],
        Maybe = true,
        Text = "query viewerEntry($animeId:ID!$lang:Lang=EN){viewer{anime(id:$animeId){...Entry}}}"
            + "fragment Entry on Entry{status episode score rewatching updatedAt anime{...AnimeCard}}"
            + "fragment AnimeCard on Anime{id shikimoriId url "
            + "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
            + "...Score}}fragment Score on Score{value acyka votes outside}",
    };

    internal static readonly Question ViewerPosts = new()
    {
        Name = "viewerPosts",
        At = ["viewer", "posts"],
        Text = "query viewerPosts($first:Int=30$after:String$lang:Lang=EN){viewer{posts(first:$first "
            + "after:$after){nodes{...Post}next}}}fragment Post on Post{id text episode createdAt likes "
            + "score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}"
            + "fragment UserCard on User{id nickname url avatar verified}fragment AnimeCard on Anime{id "
            + "shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes "
            + "adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment "
            + "Attachment on Attachment{kind url name bytes mime width height durationMs}",
    };

    internal static readonly Question ViewerFeed = new()
    {
        Name = "viewerFeed",
        At = ["viewer", "feed"],
        Text = "query viewerFeed($first:Int=30$after:String$lang:Lang=EN){viewer{feed(first:$first "
            + "after:$after){nodes{...Post}next}}}fragment Post on Post{id text episode createdAt likes "
            + "score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}"
            + "fragment UserCard on User{id nickname url avatar verified}fragment AnimeCard on Anime{id "
            + "shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes "
            + "adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment "
            + "Attachment on Attachment{kind url name bytes mime width height durationMs}",
    };

    internal static readonly Question ViewerVote = new()
    {
        Name = "viewerVote",
        At = ["post", "viewerVote"],
        Text = "query viewerVote($postId:ID!){post(id:$postId){viewerVote}}",
    };

    internal static readonly Question SetStatus = new()
    {
        Name = "setStatus",
        At = ["setStatus"],
        Change = true,
        Written = ["status"],
        Text = "mutation setStatus($animeId:ID!$status:WatchStatus$lang:Lang=EN){"
            + "setStatus(animeId:$animeId status:$status){...Entry}}fragment Entry on Entry{status "
            + "episode score rewatching updatedAt anime{...AnimeCard}}fragment AnimeCard on Anime{id "
            + "shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes "
            + "adult score{...Score}}fragment Score on Score{value acyka votes outside}",
    };

    internal static readonly Question SetProgress = new()
    {
        Name = "setProgress",
        At = ["setProgress"],
        Change = true,
        Text = "mutation setProgress($animeId:ID!$episode:Int!$rewatching:Boolean$lang:Lang=EN){"
            + "setProgress(animeId:$animeId episode:$episode rewatching:$rewatching){...Entry}}fragment "
            + "Entry on Entry{status episode score rewatching updatedAt anime{...AnimeCard}}fragment "
            + "AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster "
            + "kind status year episodes adult score{...Score}}fragment Score on Score{value acyka "
            + "votes outside}",
    };

    internal static readonly Question Rate = new()
    {
        Name = "rate",
        At = ["rate"],
        Change = true,
        Written = ["score"],
        Text = "mutation rate($animeId:ID!$score:Int$lang:Lang=EN){rate(animeId:$animeId score:$score){"
            + "...Entry}}fragment Entry on Entry{status episode score rewatching updatedAt anime{"
            + "...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url "
            + "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
            + "...Score}}fragment Score on Score{value acyka votes outside}",
    };

    internal static readonly Question List = new()
    {
        Name = "list",
        At = ["list"],
        Text = "query list($code:String!){list(code:$code){...AnimeList}}fragment AnimeList on List{"
            + "...AnimeListCard about createdAt updatedAt saves genres commentCount owner{...UserCard}"
            + "rights{...ListRights}groups{...ListGroup}}fragment AnimeListCard on List{id code url "
            + "name status color cover posters public size}fragment UserCard on User{id nickname url "
            + "avatar verified}fragment ListRights on ListRights{owner member add remove arrange edit}"
            + "fragment ListGroup on ListGroup{id name position}",
    };

    internal static readonly Question ListItems = new()
    {
        Name = "listItems",
        At = ["list", "items"],
        Text = "query listItems($code:String!$sort:ListSort=ARRANGED$text:String$first:Int=30$after:Stri"
            + "ng$lang:Lang=EN){list(code:$code){items(sort:$sort text:$text first:$first after:$after){"
            + "nodes{...ListItem}next}}}fragment ListItem on ListItem{position groupId note addedAt "
            + "anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url "
            + "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
            + "...Score}}fragment Score on Score{value acyka votes outside}",
    };

    internal static readonly Question ListComments = new()
    {
        Name = "listComments",
        At = ["list", "comments"],
        Text = "query listComments($code:String!$first:Int=30$after:String$lang:Lang=EN){"
            + "list(code:$code){comments(first:$first after:$after){nodes{...Post}next}}}fragment Post "
            + "on Post{id text episode createdAt likes score replyTo replies author{...UserCard}anime{"
            + "...AnimeCard}attachments{...Attachment}}fragment UserCard on User{id nickname url avatar "
            + "verified}fragment AnimeCard on Anime{id shikimoriId url "
            + "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
            + "...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on "
            + "Attachment{kind url name bytes mime width height durationMs}",
    };

    internal static readonly Question CreateList = new()
    {
        Name = "createList",
        At = ["createList"],
        Change = true,
        Text = "mutation createList($name:String$status:WatchStatus$color:String){createList(input:{"
            + "name:$name status:$status color:$color}){...AnimeList}}fragment AnimeList on List{"
            + "...AnimeListCard about createdAt updatedAt saves genres commentCount owner{...UserCard}"
            + "rights{...ListRights}groups{...ListGroup}}fragment AnimeListCard on List{id code url "
            + "name status color cover posters public size}fragment UserCard on User{id nickname url "
            + "avatar verified}fragment ListRights on ListRights{owner member add remove arrange edit}"
            + "fragment ListGroup on ListGroup{id name position}",
    };

    internal static readonly Question UpdateList = new()
    {
        Name = "updateList",
        At = ["updateList"],
        Change = true,
        Text = "mutation updateList($id:ID!$name:String$about:String$color:String$public:Boolean){"
            + "updateList(id:$id input:{name:$name about:$about color:$color public:$public}){"
            + "...AnimeList}}fragment AnimeList on List{...AnimeListCard about createdAt updatedAt "
            + "saves genres commentCount owner{...UserCard}rights{...ListRights}groups{...ListGroup}}"
            + "fragment AnimeListCard on List{id code url name status color cover posters public size}"
            + "fragment UserCard on User{id nickname url avatar verified}fragment ListRights on "
            + "ListRights{owner member add remove arrange edit}fragment ListGroup on ListGroup{id name "
            + "position}",
    };

    internal static readonly Question DeleteList = new()
    {
        Name = "deleteList",
        At = ["deleteList"],
        Change = true,
        Text = "mutation deleteList($id:ID!){deleteList(id:$id)}",
    };

    internal static readonly Question AddToList = new()
    {
        Name = "addToList",
        At = ["addToList"],
        Change = true,
        Text = "mutation addToList($listId:ID!$animeId:ID!$note:String){addToList(listId:$listId "
            + "animeId:$animeId note:$note){...AnimeList}}fragment AnimeList on List{...AnimeListCard "
            + "about createdAt updatedAt saves genres commentCount owner{...UserCard}rights{"
            + "...ListRights}groups{...ListGroup}}fragment AnimeListCard on List{id code url name "
            + "status color cover posters public size}fragment UserCard on User{id nickname url avatar "
            + "verified}fragment ListRights on ListRights{owner member add remove arrange edit}fragment "
            + "ListGroup on ListGroup{id name position}",
    };

    internal static readonly Question RemoveFromList = new()
    {
        Name = "removeFromList",
        At = ["removeFromList"],
        Change = true,
        Text = "mutation removeFromList($listId:ID!$animeId:ID!){removeFromList(listId:$listId "
            + "animeId:$animeId){...AnimeList}}fragment AnimeList on List{...AnimeListCard about "
            + "createdAt updatedAt saves genres commentCount owner{...UserCard}rights{...ListRights}"
            + "groups{...ListGroup}}fragment AnimeListCard on List{id code url name status color cover "
            + "posters public size}fragment UserCard on User{id nickname url avatar verified}fragment "
            + "ListRights on ListRights{owner member add remove arrange edit}fragment ListGroup on "
            + "ListGroup{id name position}",
    };

    internal static readonly Question SaveList = new()
    {
        Name = "saveList",
        At = ["saveList"],
        Change = true,
        Text = "mutation saveList($listId:ID!){saveList(listId:$listId){...AnimeList}}fragment AnimeList "
            + "on List{...AnimeListCard about createdAt updatedAt saves genres commentCount owner{"
            + "...UserCard}rights{...ListRights}groups{...ListGroup}}fragment AnimeListCard on List{id "
            + "code url name status color cover posters public size}fragment UserCard on User{id "
            + "nickname url avatar verified}fragment ListRights on ListRights{owner member add remove "
            + "arrange edit}fragment ListGroup on ListGroup{id name position}",
    };

    internal static readonly Question UnsaveList = new()
    {
        Name = "unsaveList",
        At = ["unsaveList"],
        Change = true,
        Text = "mutation unsaveList($listId:ID!){unsaveList(listId:$listId){...AnimeList}}fragment "
            + "AnimeList on List{...AnimeListCard about createdAt updatedAt saves genres commentCount "
            + "owner{...UserCard}rights{...ListRights}groups{...ListGroup}}fragment AnimeListCard on "
            + "List{id code url name status color cover posters public size}fragment UserCard on User{"
            + "id nickname url avatar verified}fragment ListRights on ListRights{owner member add "
            + "remove arrange edit}fragment ListGroup on ListGroup{id name position}",
    };

    internal static readonly Question CommentOnList = new()
    {
        Name = "commentOnList",
        At = ["commentOnList"],
        Change = true,
        Text = "mutation commentOnList($listId:ID!$text:String!$animeId:ID$lang:Lang=EN){"
            + "commentOnList(listId:$listId text:$text animeId:$animeId){...Post}}fragment Post on Post{"
            + "id text episode createdAt likes score replyTo replies author{...UserCard}anime{"
            + "...AnimeCard}attachments{...Attachment}}fragment UserCard on User{id nickname url avatar "
            + "verified}fragment AnimeCard on Anime{id shikimoriId url "
            + "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
            + "...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on "
            + "Attachment{kind url name bytes mime width height durationMs}",
    };

    internal static readonly Question User = new()
    {
        Name = "user",
        At = ["user"],
        Text = "query user($nickname:String!$lang:Lang=EN){user(nickname:$nickname){...User}}fragment "
            + "User on User{...UserCard otherNames banner bio about joinedAt followerCount "
            + "followingCount followedByViewer followsViewer counts{...UserCounts}pinned{...AnimeCard}"
            + "links{...ProfileLink}}fragment UserCard on User{id nickname url avatar verified}fragment "
            + "UserCounts on UserCounts{animes episodes}fragment AnimeCard on Anime{id shikimoriId url "
            + "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
            + "...Score}}fragment Score on Score{value acyka votes outside}fragment ProfileLink on "
            + "ProfileLink{service address label}",
    };

    internal static readonly Question SearchUsers = new()
    {
        Name = "searchUsers",
        At = ["search", "users"],
        Text = "query searchUsers($text:String!$first:Int=4){search(text:$text){users(first:$first){"
            + "...UserCard}}}fragment UserCard on User{id nickname url avatar verified}",
    };

    internal static readonly Question UserStats = new()
    {
        Name = "userStats",
        At = ["user", "stats"],
        Maybe = true,
        Text = "query userStats($nickname:String!){user(nickname:$nickname){stats{...ListStats}}}"
            + "fragment ListStats on ListStats{planned watching rewatching paused done dropped episodes "
            + "minutes rated averageScore}",
    };

    internal static readonly Question UserLists = new()
    {
        Name = "userLists",
        At = ["user", "lists"],
        Text = "query userLists($nickname:String!$first:Int=30$after:String){user(nickname:$nickname){"
            + "lists(first:$first after:$after){nodes{...AnimeListCard}next}}}fragment AnimeListCard on "
            + "List{id code url name status color cover posters public size}",
    };

    internal static readonly Question UserFollowers = new()
    {
        Name = "userFollowers",
        At = ["user", "followers"],
        Text = "query userFollowers($nickname:String!$first:Int=30$after:String){"
            + "user(nickname:$nickname){followers(first:$first after:$after){nodes{...UserCard}next}}}"
            + "fragment UserCard on User{id nickname url avatar verified}",
    };

    internal static readonly Question UserFollowing = new()
    {
        Name = "userFollowing",
        At = ["user", "following"],
        Text = "query userFollowing($nickname:String!$first:Int=30$after:String){"
            + "user(nickname:$nickname){following(first:$first after:$after){nodes{...UserCard}next}}}"
            + "fragment UserCard on User{id nickname url avatar verified}",
    };

    internal static readonly Question Posts = new()
    {
        Name = "posts",
        At = ["posts"],
        Text = "query posts($author:String$animeId:ID$first:Int=30$after:String$lang:Lang=EN){"
            + "posts(author:$author animeId:$animeId first:$first after:$after){nodes{...Post}next}}"
            + "fragment Post on Post{id text episode createdAt likes score replyTo replies author{"
            + "...UserCard}anime{...AnimeCard}attachments{...Attachment}}fragment UserCard on User{id "
            + "nickname url avatar verified}fragment AnimeCard on Anime{id shikimoriId url "
            + "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
            + "...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on "
            + "Attachment{kind url name bytes mime width height durationMs}",
    };

    internal static readonly Question Post = new()
    {
        Name = "post",
        At = ["post"],
        Text = "query post($id:ID!$lang:Lang=EN){post(id:$id){...Post}}fragment Post on Post{id text "
            + "episode createdAt likes score replyTo replies author{...UserCard}anime{...AnimeCard}"
            + "attachments{...Attachment}}fragment UserCard on User{id nickname url avatar verified}"
            + "fragment AnimeCard on Anime{id shikimoriId url "
            + "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
            + "...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on "
            + "Attachment{kind url name bytes mime width height durationMs}",
    };

    internal static readonly Question Replies = new()
    {
        Name = "replies",
        At = ["replies"],
        Text = "query replies($postId:ID!$first:Int=30$after:String$lang:Lang=EN){replies(postId:$postId "
            + "first:$first after:$after){nodes{...Post}next}}fragment Post on Post{id text episode "
            + "createdAt likes score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{"
            + "...Attachment}}fragment UserCard on User{id nickname url avatar verified}fragment "
            + "AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster "
            + "kind status year episodes adult score{...Score}}fragment Score on Score{value acyka "
            + "votes outside}fragment Attachment on Attachment{kind url name bytes mime width height "
            + "durationMs}",
    };

    internal static readonly Question SearchPosts = new()
    {
        Name = "searchPosts",
        At = ["search", "posts"],
        Text = "query searchPosts($text:String!$first:Int=3$lang:Lang=EN){search(text:$text){"
            + "posts(first:$first){...Post}}}fragment Post on Post{id text episode createdAt likes "
            + "score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}"
            + "fragment UserCard on User{id nickname url avatar verified}fragment AnimeCard on Anime{id "
            + "shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes "
            + "adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment "
            + "Attachment on Attachment{kind url name bytes mime width height durationMs}",
    };

    internal static readonly Question CreatePost = new()
    {
        Name = "createPost",
        At = ["createPost"],
        Change = true,
        Text = "mutation createPost($text:String!$animeId:ID$episode:Int$replyTo:ID$lang:Lang=EN){"
            + "createPost(input:{text:$text animeId:$animeId episode:$episode replyTo:$replyTo}){"
            + "...Post}}fragment Post on Post{id text episode createdAt likes score replyTo replies "
            + "author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}fragment UserCard on "
            + "User{id nickname url avatar verified}fragment AnimeCard on Anime{id shikimoriId url "
            + "name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{"
            + "...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on "
            + "Attachment{kind url name bytes mime width height durationMs}",
    };

    internal static readonly Question DeletePost = new()
    {
        Name = "deletePost",
        At = ["deletePost"],
        Change = true,
        Text = "mutation deletePost($id:ID!){deletePost(id:$id)}",
    };

    internal static readonly Question Vote = new()
    {
        Name = "vote",
        At = ["vote"],
        Change = true,
        Text = "mutation vote($postId:ID!$value:Int!){vote(postId:$postId value:$value)}",
    };

    internal static readonly Question Follow = new()
    {
        Name = "follow",
        At = ["follow"],
        Change = true,
        Text = "mutation follow($userId:ID!){follow(userId:$userId){...UserCard}}fragment UserCard on "
            + "User{id nickname url avatar verified}",
    };

    internal static readonly Question Unfollow = new()
    {
        Name = "unfollow",
        At = ["unfollow"],
        Change = true,
        Text = "mutation unfollow($userId:ID!){unfollow(userId:$userId){...UserCard}}fragment UserCard "
            + "on User{id nickname url avatar verified}",
    };
}
