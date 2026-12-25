// Generated from the schema. Do not edit.

package cc.acyka.api

internal object Documents {
    val anime = Question(
        name = "anime",
        at = listOf("anime"),
        text = "query anime(\$id:ID\$shikimoriId:Int\$lang:Lang=EN){anime(id:\$id shikimoriId:\$shikimoriId){" +
            "...Anime}}fragment Anime on Anime{...AnimeCard names{...AnimeNames}" +
            "description(lang:\$lang)airedFrom airedTo episodeMinutes ageRating " +
            "genres(lang:\$lang)studios screenshots}fragment AnimeCard on Anime{id shikimoriId url " +
            "name(lang:\$lang)originalName(lang:\$lang)poster kind status year episodes adult score{" +
            "...Score}}fragment Score on Score{value acyka votes outside}fragment AnimeNames on " +
            "AnimeNames{english romaji native russian synonyms}",
    )

    val catalog = Question(
        name = "catalog",
        at = listOf("catalog"),
        text = "query catalog(\$text:String\$kinds:[AnimeKind!]\$statuses:[AiringStatus!]\$genres:[String!]\$" +
            "ageRatings:[AgeRating!]\$minScore:Float\$yearFrom:Int\$yearTo:Int\$hasPoster:Boolean\$hideDon" +
            "ghua:Boolean\$hideCgi:Boolean\$sort:AnimeSort=POPULAR\$first:Int=30\$after:String\$lang:Lang=" +
            "EN){catalog(filter:{text:\$text kinds:\$kinds statuses:\$statuses genres:\$genres " +
            "ageRatings:\$ageRatings minScore:\$minScore yearFrom:\$yearFrom yearTo:\$yearTo " +
            "hasPoster:\$hasPoster hideDonghua:\$hideDonghua hideCgi:\$hideCgi}sort:\$sort first:\$first " +
            "after:\$after){nodes{...AnimeCard}next}}fragment AnimeCard on Anime{id shikimoriId url " +
            "name(lang:\$lang)originalName(lang:\$lang)poster kind status year episodes adult score{" +
            "...Score}}fragment Score on Score{value acyka votes outside}",
    )

    val animeCount = Question(
        name = "animeCount",
        at = listOf("animeCount"),
        text = "query animeCount(\$text:String\$kinds:[AnimeKind!]\$statuses:[AiringStatus!]\$genres:[String" +
            "!]\$ageRatings:[AgeRating!]\$minScore:Float\$yearFrom:Int\$yearTo:Int\$hasPoster:Boolean\$hide" +
            "Donghua:Boolean\$hideCgi:Boolean){animeCount(filter:{text:\$text kinds:\$kinds " +
            "statuses:\$statuses genres:\$genres ageRatings:\$ageRatings minScore:\$minScore " +
            "yearFrom:\$yearFrom yearTo:\$yearTo hasPoster:\$hasPoster hideDonghua:\$hideDonghua " +
            "hideCgi:\$hideCgi})}",
    )

    val randomAnime = Question(
        name = "randomAnime",
        at = listOf("randomAnime"),
        text = "query randomAnime(\$lang:Lang=EN){randomAnime{...Anime}}fragment Anime on Anime{" +
            "...AnimeCard names{...AnimeNames}description(lang:\$lang)airedFrom airedTo episodeMinutes " +
            "ageRating genres(lang:\$lang)studios screenshots}fragment AnimeCard on Anime{id " +
            "shikimoriId url name(lang:\$lang)originalName(lang:\$lang)poster kind status year episodes " +
            "adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment " +
            "AnimeNames on AnimeNames{english romaji native russian synonyms}",
    )

    val genres = Question(
        name = "genres",
        at = listOf("genres"),
        text = "query genres(\$lang:Lang=EN){genres(lang:\$lang)}",
    )

    val schedule = Question(
        name = "schedule",
        at = listOf("schedule"),
        text = "query schedule(\$lang:Lang=EN){schedule{...Airing}}fragment Airing on Airing{episode date " +
            "at aired available anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url " +
            "name(lang:\$lang)originalName(lang:\$lang)poster kind status year episodes adult score{" +
            "...Score}}fragment Score on Score{value acyka votes outside}",
    )

    val search = Question(
        name = "search",
        at = listOf("search"),
        text = "query search(\$text:String!\$lang:Lang=EN){search(text:\$text){...SearchResult}}fragment " +
            "SearchResult on SearchResult{text animes{...AnimeCard}characters{...CharacterCard}people{" +
            "...PersonCard}}fragment AnimeCard on Anime{id shikimoriId url " +
            "name(lang:\$lang)originalName(lang:\$lang)poster kind status year episodes adult score{" +
            "...Score}}fragment Score on Score{value acyka votes outside}fragment CharacterCard on " +
            "Character{id shikimoriId url name(lang:\$lang)originalName(lang:\$lang)poster}fragment " +
            "PersonCard on Person{id shikimoriId url name(lang:\$lang)originalName(lang:\$lang)poster}",
    )

    val animeCharacters = Question(
        name = "animeCharacters",
        at = listOf("anime", "characters"),
        text = "query animeCharacters(\$id:ID!\$first:Int=30\$after:String\$lang:Lang=EN){anime(id:\$id){" +
            "characters(first:\$first after:\$after){nodes{...CharacterCredit}next}}}fragment " +
            "CharacterCredit on CharacterCredit{main roles character{...CharacterCard}voices{...Voice}" +
            "}fragment CharacterCard on Character{id shikimoriId url " +
            "name(lang:\$lang)originalName(lang:\$lang)poster}fragment Voice on Voice{language person{" +
            "...PersonCard}}fragment PersonCard on Person{id shikimoriId url " +
            "name(lang:\$lang)originalName(lang:\$lang)poster}",
    )

    val animeStaff = Question(
        name = "animeStaff",
        at = listOf("anime", "staff"),
        text = "query animeStaff(\$id:ID!\$first:Int=30\$after:String\$lang:Lang=EN){anime(id:\$id){" +
            "staff(first:\$first after:\$after){nodes{...StaffCredit}next}}}fragment StaffCredit on " +
            "StaffCredit{roles person{...PersonCard}}fragment PersonCard on Person{id shikimoriId url " +
            "name(lang:\$lang)originalName(lang:\$lang)poster}",
    )

    val animeFranchise = Question(
        name = "animeFranchise",
        at = listOf("anime", "franchise"),
        text = "query animeFranchise(\$id:ID!\$lang:Lang=EN){anime(id:\$id){franchise{...FranchiseEntry}}}" +
            "fragment FranchiseEntry on FranchiseEntry{current anime{...AnimeCard}}fragment AnimeCard " +
            "on Anime{id shikimoriId url name(lang:\$lang)originalName(lang:\$lang)poster kind status " +
            "year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}",
    )

    val similarAnime = Question(
        name = "similarAnime",
        at = listOf("anime", "similar"),
        text = "query similarAnime(\$id:ID!\$lang:Lang=EN){anime(id:\$id){similar{...AnimeCard}}}fragment " +
            "AnimeCard on Anime{id shikimoriId url name(lang:\$lang)originalName(lang:\$lang)poster " +
            "kind status year episodes adult score{...Score}}fragment Score on Score{value acyka " +
            "votes outside}",
    )

    val episodeFrames = Question(
        name = "episodeFrames",
        at = listOf("anime", "episodeFrames"),
        text = "query episodeFrames(\$id:ID!){anime(id:\$id){episodeFrames{...EpisodeFrames}}}fragment " +
            "EpisodeFrames on EpisodeFrames{episode frames}",
    )

    val character = Question(
        name = "character",
        at = listOf("character"),
        text = "query character(\$id:ID!\$lang:Lang=EN){character(id:\$id){...Character}}fragment Character " +
            "on Character{...CharacterCard animeCount voices{...Voice}}fragment CharacterCard on " +
            "Character{id shikimoriId url name(lang:\$lang)originalName(lang:\$lang)poster}fragment " +
            "Voice on Voice{language person{...PersonCard}}fragment PersonCard on Person{id " +
            "shikimoriId url name(lang:\$lang)originalName(lang:\$lang)poster}",
    )

    val characterAnime = Question(
        name = "characterAnime",
        at = listOf("character", "animes"),
        text = "query characterAnime(\$id:ID!\$first:Int=30\$after:String\$lang:Lang=EN){character(id:\$id){" +
            "animes(first:\$first after:\$after){nodes{...Appearance}next}}}fragment Appearance on " +
            "Appearance{roles anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url " +
            "name(lang:\$lang)originalName(lang:\$lang)poster kind status year episodes adult score{" +
            "...Score}}fragment Score on Score{value acyka votes outside}",
    )

    val person = Question(
        name = "person",
        at = listOf("person"),
        text = "query person(\$id:ID!\$lang:Lang=EN){person(id:\$id){...Person}}fragment Person on Person{" +
            "...PersonCard nativeName website voiceActor mangaka producer animeCount roleCount}" +
            "fragment PersonCard on Person{id shikimoriId url " +
            "name(lang:\$lang)originalName(lang:\$lang)poster}",
    )

    val personAnime = Question(
        name = "personAnime",
        at = listOf("person", "animes"),
        text = "query personAnime(\$id:ID!\$first:Int=30\$after:String\$lang:Lang=EN){person(id:\$id){" +
            "animes(first:\$first after:\$after){nodes{...Appearance}next}}}fragment Appearance on " +
            "Appearance{roles anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url " +
            "name(lang:\$lang)originalName(lang:\$lang)poster kind status year episodes adult score{" +
            "...Score}}fragment Score on Score{value acyka votes outside}",
    )

    val personRoles = Question(
        name = "personRoles",
        at = listOf("person", "roles"),
        text = "query personRoles(\$id:ID!\$first:Int=30\$after:String\$lang:Lang=EN){person(id:\$id){" +
            "roles(first:\$first after:\$after){nodes{...VoicedRole}next}}}fragment VoicedRole on " +
            "VoicedRole{character{...CharacterCard}anime{...AnimeCard}}fragment CharacterCard on " +
            "Character{id shikimoriId url name(lang:\$lang)originalName(lang:\$lang)poster}fragment " +
            "AnimeCard on Anime{id shikimoriId url name(lang:\$lang)originalName(lang:\$lang)poster " +
            "kind status year episodes adult score{...Score}}fragment Score on Score{value acyka " +
            "votes outside}",
    )

    val viewer = Question(
        name = "viewer",
        at = listOf("viewer", "user"),
        text = "query viewer(\$lang:Lang=EN){viewer{user{...User}}}fragment User on User{...UserCard " +
            "otherNames banner bio about joinedAt followerCount followingCount followedByViewer " +
            "followsViewer counts{...UserCounts}pinned{...AnimeCard}links{...ProfileLink}}fragment " +
            "UserCard on User{id nickname url avatar verified}fragment UserCounts on UserCounts{" +
            "animes episodes}fragment AnimeCard on Anime{id shikimoriId url " +
            "name(lang:\$lang)originalName(lang:\$lang)poster kind status year episodes adult score{" +
            "...Score}}fragment Score on Score{value acyka votes outside}fragment ProfileLink on " +
            "ProfileLink{service address label}",
    )

    val viewerEmail = Question(
        name = "viewerEmail",
        at = listOf("viewer"),
        text = "query viewerEmail{viewer{...ViewerEmail}}fragment ViewerEmail on Viewer{email " +
            "emailVerified}",
    )

    val viewerLists = Question(
        name = "viewerLists",
        at = listOf("viewer", "lists"),
        text = "query viewerLists{viewer{lists{...AnimeListCard}}}fragment AnimeListCard on List{id code " +
            "url name status color cover posters public size}",
    )

    val viewerSavedLists = Question(
        name = "viewerSavedLists",
        at = listOf("viewer", "savedLists"),
        text = "query viewerSavedLists{viewer{savedLists{...AnimeListCard}}}fragment AnimeListCard on " +
            "List{id code url name status color cover posters public size}",
    )

    val viewerAnime = Question(
        name = "viewerAnime",
        at = listOf("viewer", "animes"),
        text = "query viewerAnime(\$status:WatchStatus\$first:Int=30\$after:String\$lang:Lang=EN){viewer{" +
            "animes(status:\$status first:\$first after:\$after){nodes{...Entry}next}}}fragment Entry on " +
            "Entry{status episode score rewatching updatedAt anime{...AnimeCard}}fragment AnimeCard " +
            "on Anime{id shikimoriId url name(lang:\$lang)originalName(lang:\$lang)poster kind status " +
            "year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}",
    )

    val viewerEntry = Question(
        name = "viewerEntry",
        at = listOf("viewer", "anime"),
        maybe = true,
        text = "query viewerEntry(\$animeId:ID!\$lang:Lang=EN){viewer{anime(id:\$animeId){...Entry}}}" +
            "fragment Entry on Entry{status episode score rewatching updatedAt anime{...AnimeCard}}" +
            "fragment AnimeCard on Anime{id shikimoriId url " +
            "name(lang:\$lang)originalName(lang:\$lang)poster kind status year episodes adult score{" +
            "...Score}}fragment Score on Score{value acyka votes outside}",
    )

    val viewerPosts = Question(
        name = "viewerPosts",
        at = listOf("viewer", "posts"),
        text = "query viewerPosts(\$first:Int=30\$after:String\$lang:Lang=EN){viewer{posts(first:\$first " +
            "after:\$after){nodes{...Post}next}}}fragment Post on Post{id text episode createdAt likes " +
            "score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}" +
            "fragment UserCard on User{id nickname url avatar verified}fragment AnimeCard on Anime{id " +
            "shikimoriId url name(lang:\$lang)originalName(lang:\$lang)poster kind status year episodes " +
            "adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment " +
            "Attachment on Attachment{kind url name bytes mime width height durationMs}",
    )

    val viewerFeed = Question(
        name = "viewerFeed",
        at = listOf("viewer", "feed"),
        text = "query viewerFeed(\$first:Int=30\$after:String\$lang:Lang=EN){viewer{feed(first:\$first " +
            "after:\$after){nodes{...Post}next}}}fragment Post on Post{id text episode createdAt likes " +
            "score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}" +
            "fragment UserCard on User{id nickname url avatar verified}fragment AnimeCard on Anime{id " +
            "shikimoriId url name(lang:\$lang)originalName(lang:\$lang)poster kind status year episodes " +
            "adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment " +
            "Attachment on Attachment{kind url name bytes mime width height durationMs}",
    )

    val viewerVote = Question(
        name = "viewerVote",
        at = listOf("post", "viewerVote"),
        text = "query viewerVote(\$postId:ID!){post(id:\$postId){viewerVote}}",
    )

    val setStatus = Question(
        name = "setStatus",
        at = listOf("setStatus"),
        change = true,
        text = "mutation setStatus(\$animeId:ID!\$status:WatchStatus\$lang:Lang=EN){" +
            "setStatus(animeId:\$animeId status:\$status){...Entry}}fragment Entry on Entry{status " +
            "episode score rewatching updatedAt anime{...AnimeCard}}fragment AnimeCard on Anime{id " +
            "shikimoriId url name(lang:\$lang)originalName(lang:\$lang)poster kind status year episodes " +
            "adult score{...Score}}fragment Score on Score{value acyka votes outside}",
    )

    val setProgress = Question(
        name = "setProgress",
        at = listOf("setProgress"),
        change = true,
        text = "mutation setProgress(\$animeId:ID!\$episode:Int!\$rewatching:Boolean\$lang:Lang=EN){" +
            "setProgress(animeId:\$animeId episode:\$episode rewatching:\$rewatching){...Entry}}fragment " +
            "Entry on Entry{status episode score rewatching updatedAt anime{...AnimeCard}}fragment " +
            "AnimeCard on Anime{id shikimoriId url name(lang:\$lang)originalName(lang:\$lang)poster " +
            "kind status year episodes adult score{...Score}}fragment Score on Score{value acyka " +
            "votes outside}",
    )

    val rate = Question(
        name = "rate",
        at = listOf("rate"),
        change = true,
        text = "mutation rate(\$animeId:ID!\$score:Int\$lang:Lang=EN){rate(animeId:\$animeId score:\$score){" +
            "...Entry}}fragment Entry on Entry{status episode score rewatching updatedAt anime{" +
            "...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url " +
            "name(lang:\$lang)originalName(lang:\$lang)poster kind status year episodes adult score{" +
            "...Score}}fragment Score on Score{value acyka votes outside}",
    )

    val list = Question(
        name = "list",
        at = listOf("list"),
        text = "query list(\$code:String!){list(code:\$code){...AnimeList}}fragment AnimeList on List{" +
            "...AnimeListCard about createdAt updatedAt saves genres commentCount owner{...UserCard}" +
            "rights{...ListRights}groups{...ListGroup}}fragment AnimeListCard on List{id code url " +
            "name status color cover posters public size}fragment UserCard on User{id nickname url " +
            "avatar verified}fragment ListRights on ListRights{owner member add remove arrange edit}" +
            "fragment ListGroup on ListGroup{id name position}",
    )

    val listItems = Question(
        name = "listItems",
        at = listOf("list", "items"),
        text = "query listItems(\$code:String!\$sort:ListSort=ARRANGED\$text:String\$first:Int=30\$after:Stri" +
            "ng\$lang:Lang=EN){list(code:\$code){items(sort:\$sort text:\$text first:\$first after:\$after){" +
            "nodes{...ListItem}next}}}fragment ListItem on ListItem{position groupId note addedAt " +
            "anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url " +
            "name(lang:\$lang)originalName(lang:\$lang)poster kind status year episodes adult score{" +
            "...Score}}fragment Score on Score{value acyka votes outside}",
    )

    val listComments = Question(
        name = "listComments",
        at = listOf("list", "comments"),
        text = "query listComments(\$code:String!\$first:Int=30\$after:String\$lang:Lang=EN){" +
            "list(code:\$code){comments(first:\$first after:\$after){nodes{...Post}next}}}fragment Post " +
            "on Post{id text episode createdAt likes score replyTo replies author{...UserCard}anime{" +
            "...AnimeCard}attachments{...Attachment}}fragment UserCard on User{id nickname url avatar " +
            "verified}fragment AnimeCard on Anime{id shikimoriId url " +
            "name(lang:\$lang)originalName(lang:\$lang)poster kind status year episodes adult score{" +
            "...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on " +
            "Attachment{kind url name bytes mime width height durationMs}",
    )

    val createList = Question(
        name = "createList",
        at = listOf("createList"),
        change = true,
        text = "mutation createList(\$name:String\$status:WatchStatus\$color:String){createList(input:{" +
            "name:\$name status:\$status color:\$color}){...AnimeList}}fragment AnimeList on List{" +
            "...AnimeListCard about createdAt updatedAt saves genres commentCount owner{...UserCard}" +
            "rights{...ListRights}groups{...ListGroup}}fragment AnimeListCard on List{id code url " +
            "name status color cover posters public size}fragment UserCard on User{id nickname url " +
            "avatar verified}fragment ListRights on ListRights{owner member add remove arrange edit}" +
            "fragment ListGroup on ListGroup{id name position}",
    )

    val updateList = Question(
        name = "updateList",
        at = listOf("updateList"),
        change = true,
        text = "mutation updateList(\$id:ID!\$name:String\$about:String\$color:String\$public:Boolean){" +
            "updateList(id:\$id input:{name:\$name about:\$about color:\$color public:\$public}){" +
            "...AnimeList}}fragment AnimeList on List{...AnimeListCard about createdAt updatedAt " +
            "saves genres commentCount owner{...UserCard}rights{...ListRights}groups{...ListGroup}}" +
            "fragment AnimeListCard on List{id code url name status color cover posters public size}" +
            "fragment UserCard on User{id nickname url avatar verified}fragment ListRights on " +
            "ListRights{owner member add remove arrange edit}fragment ListGroup on ListGroup{id name " +
            "position}",
    )

    val deleteList = Question(
        name = "deleteList",
        at = listOf("deleteList"),
        change = true,
        text = "mutation deleteList(\$id:ID!){deleteList(id:\$id)}",
    )

    val addToList = Question(
        name = "addToList",
        at = listOf("addToList"),
        change = true,
        text = "mutation addToList(\$listId:ID!\$animeId:ID!\$note:String){addToList(listId:\$listId " +
            "animeId:\$animeId note:\$note){...AnimeList}}fragment AnimeList on List{...AnimeListCard " +
            "about createdAt updatedAt saves genres commentCount owner{...UserCard}rights{" +
            "...ListRights}groups{...ListGroup}}fragment AnimeListCard on List{id code url name " +
            "status color cover posters public size}fragment UserCard on User{id nickname url avatar " +
            "verified}fragment ListRights on ListRights{owner member add remove arrange edit}fragment " +
            "ListGroup on ListGroup{id name position}",
    )

    val removeFromList = Question(
        name = "removeFromList",
        at = listOf("removeFromList"),
        change = true,
        text = "mutation removeFromList(\$listId:ID!\$animeId:ID!){removeFromList(listId:\$listId " +
            "animeId:\$animeId){...AnimeList}}fragment AnimeList on List{...AnimeListCard about " +
            "createdAt updatedAt saves genres commentCount owner{...UserCard}rights{...ListRights}" +
            "groups{...ListGroup}}fragment AnimeListCard on List{id code url name status color cover " +
            "posters public size}fragment UserCard on User{id nickname url avatar verified}fragment " +
            "ListRights on ListRights{owner member add remove arrange edit}fragment ListGroup on " +
            "ListGroup{id name position}",
    )

    val saveList = Question(
        name = "saveList",
        at = listOf("saveList"),
        change = true,
        text = "mutation saveList(\$listId:ID!){saveList(listId:\$listId){...AnimeList}}fragment AnimeList " +
            "on List{...AnimeListCard about createdAt updatedAt saves genres commentCount owner{" +
            "...UserCard}rights{...ListRights}groups{...ListGroup}}fragment AnimeListCard on List{id " +
            "code url name status color cover posters public size}fragment UserCard on User{id " +
            "nickname url avatar verified}fragment ListRights on ListRights{owner member add remove " +
            "arrange edit}fragment ListGroup on ListGroup{id name position}",
    )

    val unsaveList = Question(
        name = "unsaveList",
        at = listOf("unsaveList"),
        change = true,
        text = "mutation unsaveList(\$listId:ID!){unsaveList(listId:\$listId){...AnimeList}}fragment " +
            "AnimeList on List{...AnimeListCard about createdAt updatedAt saves genres commentCount " +
            "owner{...UserCard}rights{...ListRights}groups{...ListGroup}}fragment AnimeListCard on " +
            "List{id code url name status color cover posters public size}fragment UserCard on User{" +
            "id nickname url avatar verified}fragment ListRights on ListRights{owner member add " +
            "remove arrange edit}fragment ListGroup on ListGroup{id name position}",
    )

    val commentOnList = Question(
        name = "commentOnList",
        at = listOf("commentOnList"),
        change = true,
        text = "mutation commentOnList(\$listId:ID!\$text:String!\$animeId:ID\$lang:Lang=EN){" +
            "commentOnList(listId:\$listId text:\$text animeId:\$animeId){...Post}}fragment Post on Post{" +
            "id text episode createdAt likes score replyTo replies author{...UserCard}anime{" +
            "...AnimeCard}attachments{...Attachment}}fragment UserCard on User{id nickname url avatar " +
            "verified}fragment AnimeCard on Anime{id shikimoriId url " +
            "name(lang:\$lang)originalName(lang:\$lang)poster kind status year episodes adult score{" +
            "...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on " +
            "Attachment{kind url name bytes mime width height durationMs}",
    )

    val user = Question(
        name = "user",
        at = listOf("user"),
        text = "query user(\$nickname:String!\$lang:Lang=EN){user(nickname:\$nickname){...User}}fragment " +
            "User on User{...UserCard otherNames banner bio about joinedAt followerCount " +
            "followingCount followedByViewer followsViewer counts{...UserCounts}pinned{...AnimeCard}" +
            "links{...ProfileLink}}fragment UserCard on User{id nickname url avatar verified}fragment " +
            "UserCounts on UserCounts{animes episodes}fragment AnimeCard on Anime{id shikimoriId url " +
            "name(lang:\$lang)originalName(lang:\$lang)poster kind status year episodes adult score{" +
            "...Score}}fragment Score on Score{value acyka votes outside}fragment ProfileLink on " +
            "ProfileLink{service address label}",
    )

    val searchUsers = Question(
        name = "searchUsers",
        at = listOf("search", "users"),
        text = "query searchUsers(\$text:String!\$first:Int=4){search(text:\$text){users(first:\$first){" +
            "...UserCard}}}fragment UserCard on User{id nickname url avatar verified}",
    )

    val userStats = Question(
        name = "userStats",
        at = listOf("user", "stats"),
        maybe = true,
        text = "query userStats(\$nickname:String!){user(nickname:\$nickname){stats{...ListStats}}}" +
            "fragment ListStats on ListStats{planned watching rewatching paused done dropped episodes " +
            "minutes rated averageScore}",
    )

    val userLists = Question(
        name = "userLists",
        at = listOf("user", "lists"),
        text = "query userLists(\$nickname:String!\$first:Int=30\$after:String){user(nickname:\$nickname){" +
            "lists(first:\$first after:\$after){nodes{...AnimeListCard}next}}}fragment AnimeListCard on " +
            "List{id code url name status color cover posters public size}",
    )

    val userFollowers = Question(
        name = "userFollowers",
        at = listOf("user", "followers"),
        text = "query userFollowers(\$nickname:String!\$first:Int=30\$after:String){" +
            "user(nickname:\$nickname){followers(first:\$first after:\$after){nodes{...UserCard}next}}}" +
            "fragment UserCard on User{id nickname url avatar verified}",
    )

    val userFollowing = Question(
        name = "userFollowing",
        at = listOf("user", "following"),
        text = "query userFollowing(\$nickname:String!\$first:Int=30\$after:String){" +
            "user(nickname:\$nickname){following(first:\$first after:\$after){nodes{...UserCard}next}}}" +
            "fragment UserCard on User{id nickname url avatar verified}",
    )

    val posts = Question(
        name = "posts",
        at = listOf("posts"),
        text = "query posts(\$author:String\$animeId:ID\$first:Int=30\$after:String\$lang:Lang=EN){" +
            "posts(author:\$author animeId:\$animeId first:\$first after:\$after){nodes{...Post}next}}" +
            "fragment Post on Post{id text episode createdAt likes score replyTo replies author{" +
            "...UserCard}anime{...AnimeCard}attachments{...Attachment}}fragment UserCard on User{id " +
            "nickname url avatar verified}fragment AnimeCard on Anime{id shikimoriId url " +
            "name(lang:\$lang)originalName(lang:\$lang)poster kind status year episodes adult score{" +
            "...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on " +
            "Attachment{kind url name bytes mime width height durationMs}",
    )

    val post = Question(
        name = "post",
        at = listOf("post"),
        text = "query post(\$id:ID!\$lang:Lang=EN){post(id:\$id){...Post}}fragment Post on Post{id text " +
            "episode createdAt likes score replyTo replies author{...UserCard}anime{...AnimeCard}" +
            "attachments{...Attachment}}fragment UserCard on User{id nickname url avatar verified}" +
            "fragment AnimeCard on Anime{id shikimoriId url " +
            "name(lang:\$lang)originalName(lang:\$lang)poster kind status year episodes adult score{" +
            "...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on " +
            "Attachment{kind url name bytes mime width height durationMs}",
    )

    val replies = Question(
        name = "replies",
        at = listOf("replies"),
        text = "query replies(\$postId:ID!\$first:Int=30\$after:String\$lang:Lang=EN){replies(postId:\$postId " +
            "first:\$first after:\$after){nodes{...Post}next}}fragment Post on Post{id text episode " +
            "createdAt likes score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{" +
            "...Attachment}}fragment UserCard on User{id nickname url avatar verified}fragment " +
            "AnimeCard on Anime{id shikimoriId url name(lang:\$lang)originalName(lang:\$lang)poster " +
            "kind status year episodes adult score{...Score}}fragment Score on Score{value acyka " +
            "votes outside}fragment Attachment on Attachment{kind url name bytes mime width height " +
            "durationMs}",
    )

    val searchPosts = Question(
        name = "searchPosts",
        at = listOf("search", "posts"),
        text = "query searchPosts(\$text:String!\$first:Int=3\$lang:Lang=EN){search(text:\$text){" +
            "posts(first:\$first){...Post}}}fragment Post on Post{id text episode createdAt likes " +
            "score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}" +
            "fragment UserCard on User{id nickname url avatar verified}fragment AnimeCard on Anime{id " +
            "shikimoriId url name(lang:\$lang)originalName(lang:\$lang)poster kind status year episodes " +
            "adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment " +
            "Attachment on Attachment{kind url name bytes mime width height durationMs}",
    )

    val createPost = Question(
        name = "createPost",
        at = listOf("createPost"),
        change = true,
        text = "mutation createPost(\$text:String!\$animeId:ID\$episode:Int\$replyTo:ID\$lang:Lang=EN){" +
            "createPost(input:{text:\$text animeId:\$animeId episode:\$episode replyTo:\$replyTo}){" +
            "...Post}}fragment Post on Post{id text episode createdAt likes score replyTo replies " +
            "author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}fragment UserCard on " +
            "User{id nickname url avatar verified}fragment AnimeCard on Anime{id shikimoriId url " +
            "name(lang:\$lang)originalName(lang:\$lang)poster kind status year episodes adult score{" +
            "...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on " +
            "Attachment{kind url name bytes mime width height durationMs}",
    )

    val deletePost = Question(
        name = "deletePost",
        at = listOf("deletePost"),
        change = true,
        text = "mutation deletePost(\$id:ID!){deletePost(id:\$id)}",
    )

    val vote = Question(
        name = "vote",
        at = listOf("vote"),
        change = true,
        text = "mutation vote(\$postId:ID!\$value:Int!){vote(postId:\$postId value:\$value)}",
    )

    val follow = Question(
        name = "follow",
        at = listOf("follow"),
        change = true,
        text = "mutation follow(\$userId:ID!){follow(userId:\$userId){...UserCard}}fragment UserCard on " +
            "User{id nickname url avatar verified}",
    )

    val unfollow = Question(
        name = "unfollow",
        at = listOf("unfollow"),
        change = true,
        text = "mutation unfollow(\$userId:ID!){unfollow(userId:\$userId){...UserCard}}fragment UserCard " +
            "on User{id nickname url avatar verified}",
    )
}
