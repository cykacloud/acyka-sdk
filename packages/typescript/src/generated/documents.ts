// Generated from the schema. Do not edit.

import type { Question } from '../core.js';

export const anime: Question = {
	name: 'anime',
	at: ['anime'],
	text: 'query anime($id:ID$shikimoriId:Int$lang:Lang=EN){anime(id:$id shikimoriId:$shikimoriId){...Anime}}fragment Anime on Anime{...AnimeCard names{...AnimeNames}description(lang:$lang)airedFrom airedTo episodeMinutes ageRating genres(lang:$lang)studios screenshots}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment AnimeNames on AnimeNames{english romaji native russian synonyms}'
};

export const catalog: Question = {
	name: 'catalog',
	at: ['catalog'],
	text: 'query catalog($text:String$kinds:[AnimeKind!]$statuses:[AiringStatus!]$genres:[String!]$ageRatings:[AgeRating!]$minScore:Float$yearFrom:Int$yearTo:Int$hasPoster:Boolean$hideDonghua:Boolean$hideCgi:Boolean$sort:AnimeSort=POPULAR$first:Int=30$after:String$lang:Lang=EN){catalog(filter:{text:$text kinds:$kinds statuses:$statuses genres:$genres ageRatings:$ageRatings minScore:$minScore yearFrom:$yearFrom yearTo:$yearTo hasPoster:$hasPoster hideDonghua:$hideDonghua hideCgi:$hideCgi}sort:$sort first:$first after:$after){nodes{...AnimeCard}next}}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}'
};

export const animeCount: Question = {
	name: 'animeCount',
	at: ['animeCount'],
	text: 'query animeCount($text:String$kinds:[AnimeKind!]$statuses:[AiringStatus!]$genres:[String!]$ageRatings:[AgeRating!]$minScore:Float$yearFrom:Int$yearTo:Int$hasPoster:Boolean$hideDonghua:Boolean$hideCgi:Boolean){animeCount(filter:{text:$text kinds:$kinds statuses:$statuses genres:$genres ageRatings:$ageRatings minScore:$minScore yearFrom:$yearFrom yearTo:$yearTo hasPoster:$hasPoster hideDonghua:$hideDonghua hideCgi:$hideCgi})}'
};

export const randomAnime: Question = {
	name: 'randomAnime',
	at: ['randomAnime'],
	text: 'query randomAnime($lang:Lang=EN){randomAnime{...Anime}}fragment Anime on Anime{...AnimeCard names{...AnimeNames}description(lang:$lang)airedFrom airedTo episodeMinutes ageRating genres(lang:$lang)studios screenshots}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment AnimeNames on AnimeNames{english romaji native russian synonyms}'
};

export const genres: Question = {
	name: 'genres',
	at: ['genres'],
	text: 'query genres($lang:Lang=EN){genres(lang:$lang)}'
};

export const schedule: Question = {
	name: 'schedule',
	at: ['schedule'],
	text: 'query schedule($lang:Lang=EN){schedule{...Airing}}fragment Airing on Airing{episode date at aired available anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}'
};

export const search: Question = {
	name: 'search',
	at: ['search'],
	text: 'query search($text:String!$lang:Lang=EN){search(text:$text){...SearchResult}}fragment SearchResult on SearchResult{text animes{...AnimeCard}characters{...CharacterCard}people{...PersonCard}}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment CharacterCard on Character{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}fragment PersonCard on Person{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}'
};

export const animeCharacters: Question = {
	name: 'animeCharacters',
	at: ['anime', 'characters'],
	text: 'query animeCharacters($id:ID!$first:Int=30$after:String$lang:Lang=EN){anime(id:$id){characters(first:$first after:$after){nodes{...CharacterCredit}next}}}fragment CharacterCredit on CharacterCredit{main roles character{...CharacterCard}voices{...Voice}}fragment CharacterCard on Character{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}fragment Voice on Voice{language person{...PersonCard}}fragment PersonCard on Person{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}'
};

export const animeStaff: Question = {
	name: 'animeStaff',
	at: ['anime', 'staff'],
	text: 'query animeStaff($id:ID!$first:Int=30$after:String$lang:Lang=EN){anime(id:$id){staff(first:$first after:$after){nodes{...StaffCredit}next}}}fragment StaffCredit on StaffCredit{roles person{...PersonCard}}fragment PersonCard on Person{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}'
};

export const animeFranchise: Question = {
	name: 'animeFranchise',
	at: ['anime', 'franchise'],
	text: 'query animeFranchise($id:ID!$lang:Lang=EN){anime(id:$id){franchise{...FranchiseEntry}}}fragment FranchiseEntry on FranchiseEntry{current anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}'
};

export const similarAnime: Question = {
	name: 'similarAnime',
	at: ['anime', 'similar'],
	text: 'query similarAnime($id:ID!$lang:Lang=EN){anime(id:$id){similar{...AnimeCard}}}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}'
};

export const episodeFrames: Question = {
	name: 'episodeFrames',
	at: ['anime', 'episodeFrames'],
	text: 'query episodeFrames($id:ID!){anime(id:$id){episodeFrames{...EpisodeFrames}}}fragment EpisodeFrames on EpisodeFrames{episode frames}'
};

export const character: Question = {
	name: 'character',
	at: ['character'],
	text: 'query character($id:ID!$lang:Lang=EN){character(id:$id){...Character}}fragment Character on Character{...CharacterCard animeCount voices{...Voice}}fragment CharacterCard on Character{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}fragment Voice on Voice{language person{...PersonCard}}fragment PersonCard on Person{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}'
};

export const characterAnime: Question = {
	name: 'characterAnime',
	at: ['character', 'animes'],
	text: 'query characterAnime($id:ID!$first:Int=30$after:String$lang:Lang=EN){character(id:$id){animes(first:$first after:$after){nodes{...Appearance}next}}}fragment Appearance on Appearance{roles anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}'
};

export const person: Question = {
	name: 'person',
	at: ['person'],
	text: 'query person($id:ID!$lang:Lang=EN){person(id:$id){...Person}}fragment Person on Person{...PersonCard nativeName website voiceActor mangaka producer animeCount roleCount}fragment PersonCard on Person{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}'
};

export const personAnime: Question = {
	name: 'personAnime',
	at: ['person', 'animes'],
	text: 'query personAnime($id:ID!$first:Int=30$after:String$lang:Lang=EN){person(id:$id){animes(first:$first after:$after){nodes{...Appearance}next}}}fragment Appearance on Appearance{roles anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}'
};

export const personRoles: Question = {
	name: 'personRoles',
	at: ['person', 'roles'],
	text: 'query personRoles($id:ID!$first:Int=30$after:String$lang:Lang=EN){person(id:$id){roles(first:$first after:$after){nodes{...VoicedRole}next}}}fragment VoicedRole on VoicedRole{character{...CharacterCard}anime{...AnimeCard}}fragment CharacterCard on Character{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}'
};

export const viewer: Question = {
	name: 'viewer',
	at: ['viewer', 'user'],
	text: 'query viewer($lang:Lang=EN){viewer{user{...User}}}fragment User on User{...UserCard otherNames banner bio about joinedAt followerCount followingCount followedByViewer followsViewer counts{...UserCounts}pinned{...AnimeCard}links{...ProfileLink}}fragment UserCard on User{id nickname url avatar verified}fragment UserCounts on UserCounts{animes episodes}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment ProfileLink on ProfileLink{service address label}'
};

export const viewerEmail: Question = {
	name: 'viewerEmail',
	at: ['viewer'],
	text: 'query viewerEmail{viewer{...ViewerEmail}}fragment ViewerEmail on Viewer{email emailVerified}'
};

export const viewerLists: Question = {
	name: 'viewerLists',
	at: ['viewer', 'lists'],
	text: 'query viewerLists{viewer{lists{...AnimeListCard}}}fragment AnimeListCard on List{id code url name status color cover posters public size}'
};

export const viewerSavedLists: Question = {
	name: 'viewerSavedLists',
	at: ['viewer', 'savedLists'],
	text: 'query viewerSavedLists{viewer{savedLists{...AnimeListCard}}}fragment AnimeListCard on List{id code url name status color cover posters public size}'
};

export const viewerAnime: Question = {
	name: 'viewerAnime',
	at: ['viewer', 'animes'],
	text: 'query viewerAnime($status:WatchStatus$first:Int=30$after:String$lang:Lang=EN){viewer{animes(status:$status first:$first after:$after){nodes{...Entry}next}}}fragment Entry on Entry{status episode score rewatching updatedAt anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}'
};

export const viewerEntry: Question = {
	name: 'viewerEntry',
	at: ['viewer', 'anime'],
	maybe: true,
	text: 'query viewerEntry($animeId:ID!$lang:Lang=EN){viewer{anime(id:$animeId){...Entry}}}fragment Entry on Entry{status episode score rewatching updatedAt anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}'
};

export const viewerPosts: Question = {
	name: 'viewerPosts',
	at: ['viewer', 'posts'],
	text: 'query viewerPosts($first:Int=30$after:String$lang:Lang=EN){viewer{posts(first:$first after:$after){nodes{...Post}next}}}fragment Post on Post{id text episode createdAt likes score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}fragment UserCard on User{id nickname url avatar verified}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on Attachment{kind url name bytes mime width height durationMs}'
};

export const viewerFeed: Question = {
	name: 'viewerFeed',
	at: ['viewer', 'feed'],
	text: 'query viewerFeed($first:Int=30$after:String$lang:Lang=EN){viewer{feed(first:$first after:$after){nodes{...Post}next}}}fragment Post on Post{id text episode createdAt likes score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}fragment UserCard on User{id nickname url avatar verified}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on Attachment{kind url name bytes mime width height durationMs}'
};

export const viewerVote: Question = {
	name: 'viewerVote',
	at: ['post', 'viewerVote'],
	text: 'query viewerVote($postId:ID!){post(id:$postId){viewerVote}}'
};

export const setStatus: Question = {
	name: 'setStatus',
	at: ['setStatus'],
	change: true,
	text: 'mutation setStatus($animeId:ID!$status:WatchStatus$lang:Lang=EN){setStatus(animeId:$animeId status:$status){...Entry}}fragment Entry on Entry{status episode score rewatching updatedAt anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}'
};

export const setProgress: Question = {
	name: 'setProgress',
	at: ['setProgress'],
	change: true,
	text: 'mutation setProgress($animeId:ID!$episode:Int!$rewatching:Boolean$lang:Lang=EN){setProgress(animeId:$animeId episode:$episode rewatching:$rewatching){...Entry}}fragment Entry on Entry{status episode score rewatching updatedAt anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}'
};

export const rate: Question = {
	name: 'rate',
	at: ['rate'],
	change: true,
	text: 'mutation rate($animeId:ID!$score:Int$lang:Lang=EN){rate(animeId:$animeId score:$score){...Entry}}fragment Entry on Entry{status episode score rewatching updatedAt anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}'
};

export const list: Question = {
	name: 'list',
	at: ['list'],
	text: 'query list($code:String!){list(code:$code){...AnimeList}}fragment AnimeList on List{...AnimeListCard about createdAt updatedAt saves genres commentCount owner{...UserCard}rights{...ListRights}groups{...ListGroup}}fragment AnimeListCard on List{id code url name status color cover posters public size}fragment UserCard on User{id nickname url avatar verified}fragment ListRights on ListRights{owner member add remove arrange edit}fragment ListGroup on ListGroup{id name position}'
};

export const listItems: Question = {
	name: 'listItems',
	at: ['list', 'items'],
	text: 'query listItems($code:String!$sort:ListSort=ARRANGED$text:String$first:Int=30$after:String$lang:Lang=EN){list(code:$code){items(sort:$sort text:$text first:$first after:$after){nodes{...ListItem}next}}}fragment ListItem on ListItem{position groupId note addedAt anime{...AnimeCard}}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}'
};

export const listComments: Question = {
	name: 'listComments',
	at: ['list', 'comments'],
	text: 'query listComments($code:String!$first:Int=30$after:String$lang:Lang=EN){list(code:$code){comments(first:$first after:$after){nodes{...Post}next}}}fragment Post on Post{id text episode createdAt likes score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}fragment UserCard on User{id nickname url avatar verified}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on Attachment{kind url name bytes mime width height durationMs}'
};

export const createList: Question = {
	name: 'createList',
	at: ['createList'],
	change: true,
	text: 'mutation createList($name:String$status:WatchStatus$color:String){createList(input:{name:$name status:$status color:$color}){...AnimeList}}fragment AnimeList on List{...AnimeListCard about createdAt updatedAt saves genres commentCount owner{...UserCard}rights{...ListRights}groups{...ListGroup}}fragment AnimeListCard on List{id code url name status color cover posters public size}fragment UserCard on User{id nickname url avatar verified}fragment ListRights on ListRights{owner member add remove arrange edit}fragment ListGroup on ListGroup{id name position}'
};

export const updateList: Question = {
	name: 'updateList',
	at: ['updateList'],
	change: true,
	text: 'mutation updateList($id:ID!$name:String$about:String$color:String$public:Boolean){updateList(id:$id input:{name:$name about:$about color:$color public:$public}){...AnimeList}}fragment AnimeList on List{...AnimeListCard about createdAt updatedAt saves genres commentCount owner{...UserCard}rights{...ListRights}groups{...ListGroup}}fragment AnimeListCard on List{id code url name status color cover posters public size}fragment UserCard on User{id nickname url avatar verified}fragment ListRights on ListRights{owner member add remove arrange edit}fragment ListGroup on ListGroup{id name position}'
};

export const deleteList: Question = {
	name: 'deleteList',
	at: ['deleteList'],
	change: true,
	text: 'mutation deleteList($id:ID!){deleteList(id:$id)}'
};

export const addToList: Question = {
	name: 'addToList',
	at: ['addToList'],
	change: true,
	text: 'mutation addToList($listId:ID!$animeId:ID!$note:String){addToList(listId:$listId animeId:$animeId note:$note){...AnimeList}}fragment AnimeList on List{...AnimeListCard about createdAt updatedAt saves genres commentCount owner{...UserCard}rights{...ListRights}groups{...ListGroup}}fragment AnimeListCard on List{id code url name status color cover posters public size}fragment UserCard on User{id nickname url avatar verified}fragment ListRights on ListRights{owner member add remove arrange edit}fragment ListGroup on ListGroup{id name position}'
};

export const removeFromList: Question = {
	name: 'removeFromList',
	at: ['removeFromList'],
	change: true,
	text: 'mutation removeFromList($listId:ID!$animeId:ID!){removeFromList(listId:$listId animeId:$animeId){...AnimeList}}fragment AnimeList on List{...AnimeListCard about createdAt updatedAt saves genres commentCount owner{...UserCard}rights{...ListRights}groups{...ListGroup}}fragment AnimeListCard on List{id code url name status color cover posters public size}fragment UserCard on User{id nickname url avatar verified}fragment ListRights on ListRights{owner member add remove arrange edit}fragment ListGroup on ListGroup{id name position}'
};

export const saveList: Question = {
	name: 'saveList',
	at: ['saveList'],
	change: true,
	text: 'mutation saveList($listId:ID!){saveList(listId:$listId){...AnimeList}}fragment AnimeList on List{...AnimeListCard about createdAt updatedAt saves genres commentCount owner{...UserCard}rights{...ListRights}groups{...ListGroup}}fragment AnimeListCard on List{id code url name status color cover posters public size}fragment UserCard on User{id nickname url avatar verified}fragment ListRights on ListRights{owner member add remove arrange edit}fragment ListGroup on ListGroup{id name position}'
};

export const unsaveList: Question = {
	name: 'unsaveList',
	at: ['unsaveList'],
	change: true,
	text: 'mutation unsaveList($listId:ID!){unsaveList(listId:$listId){...AnimeList}}fragment AnimeList on List{...AnimeListCard about createdAt updatedAt saves genres commentCount owner{...UserCard}rights{...ListRights}groups{...ListGroup}}fragment AnimeListCard on List{id code url name status color cover posters public size}fragment UserCard on User{id nickname url avatar verified}fragment ListRights on ListRights{owner member add remove arrange edit}fragment ListGroup on ListGroup{id name position}'
};

export const commentOnList: Question = {
	name: 'commentOnList',
	at: ['commentOnList'],
	change: true,
	text: 'mutation commentOnList($listId:ID!$text:String!$animeId:ID$lang:Lang=EN){commentOnList(listId:$listId text:$text animeId:$animeId){...Post}}fragment Post on Post{id text episode createdAt likes score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}fragment UserCard on User{id nickname url avatar verified}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on Attachment{kind url name bytes mime width height durationMs}'
};

export const user: Question = {
	name: 'user',
	at: ['user'],
	text: 'query user($nickname:String!$lang:Lang=EN){user(nickname:$nickname){...User}}fragment User on User{...UserCard otherNames banner bio about joinedAt followerCount followingCount followedByViewer followsViewer counts{...UserCounts}pinned{...AnimeCard}links{...ProfileLink}}fragment UserCard on User{id nickname url avatar verified}fragment UserCounts on UserCounts{animes episodes}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment ProfileLink on ProfileLink{service address label}'
};

export const searchUsers: Question = {
	name: 'searchUsers',
	at: ['search', 'users'],
	text: 'query searchUsers($text:String!$first:Int=4){search(text:$text){users(first:$first){...UserCard}}}fragment UserCard on User{id nickname url avatar verified}'
};

export const userStats: Question = {
	name: 'userStats',
	at: ['user', 'stats'],
	maybe: true,
	text: 'query userStats($nickname:String!){user(nickname:$nickname){stats{...ListStats}}}fragment ListStats on ListStats{planned watching rewatching paused done dropped episodes minutes rated averageScore}'
};

export const userLists: Question = {
	name: 'userLists',
	at: ['user', 'lists'],
	text: 'query userLists($nickname:String!$first:Int=30$after:String){user(nickname:$nickname){lists(first:$first after:$after){nodes{...AnimeListCard}next}}}fragment AnimeListCard on List{id code url name status color cover posters public size}'
};

export const userFollowers: Question = {
	name: 'userFollowers',
	at: ['user', 'followers'],
	text: 'query userFollowers($nickname:String!$first:Int=30$after:String){user(nickname:$nickname){followers(first:$first after:$after){nodes{...UserCard}next}}}fragment UserCard on User{id nickname url avatar verified}'
};

export const userFollowing: Question = {
	name: 'userFollowing',
	at: ['user', 'following'],
	text: 'query userFollowing($nickname:String!$first:Int=30$after:String){user(nickname:$nickname){following(first:$first after:$after){nodes{...UserCard}next}}}fragment UserCard on User{id nickname url avatar verified}'
};

export const posts: Question = {
	name: 'posts',
	at: ['posts'],
	text: 'query posts($author:String$animeId:ID$first:Int=30$after:String$lang:Lang=EN){posts(author:$author animeId:$animeId first:$first after:$after){nodes{...Post}next}}fragment Post on Post{id text episode createdAt likes score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}fragment UserCard on User{id nickname url avatar verified}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on Attachment{kind url name bytes mime width height durationMs}'
};

export const post: Question = {
	name: 'post',
	at: ['post'],
	text: 'query post($id:ID!$lang:Lang=EN){post(id:$id){...Post}}fragment Post on Post{id text episode createdAt likes score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}fragment UserCard on User{id nickname url avatar verified}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on Attachment{kind url name bytes mime width height durationMs}'
};

export const replies: Question = {
	name: 'replies',
	at: ['replies'],
	text: 'query replies($postId:ID!$first:Int=30$after:String$lang:Lang=EN){replies(postId:$postId first:$first after:$after){nodes{...Post}next}}fragment Post on Post{id text episode createdAt likes score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}fragment UserCard on User{id nickname url avatar verified}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on Attachment{kind url name bytes mime width height durationMs}'
};

export const searchPosts: Question = {
	name: 'searchPosts',
	at: ['search', 'posts'],
	text: 'query searchPosts($text:String!$first:Int=3$lang:Lang=EN){search(text:$text){posts(first:$first){...Post}}}fragment Post on Post{id text episode createdAt likes score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}fragment UserCard on User{id nickname url avatar verified}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on Attachment{kind url name bytes mime width height durationMs}'
};

export const createPost: Question = {
	name: 'createPost',
	at: ['createPost'],
	change: true,
	text: 'mutation createPost($text:String!$animeId:ID$episode:Int$replyTo:ID$lang:Lang=EN){createPost(input:{text:$text animeId:$animeId episode:$episode replyTo:$replyTo}){...Post}}fragment Post on Post{id text episode createdAt likes score replyTo replies author{...UserCard}anime{...AnimeCard}attachments{...Attachment}}fragment UserCard on User{id nickname url avatar verified}fragment AnimeCard on Anime{id shikimoriId url name(lang:$lang)originalName(lang:$lang)poster kind status year episodes adult score{...Score}}fragment Score on Score{value acyka votes outside}fragment Attachment on Attachment{kind url name bytes mime width height durationMs}'
};

export const deletePost: Question = {
	name: 'deletePost',
	at: ['deletePost'],
	change: true,
	text: 'mutation deletePost($id:ID!){deletePost(id:$id)}'
};

export const vote: Question = {
	name: 'vote',
	at: ['vote'],
	change: true,
	text: 'mutation vote($postId:ID!$value:Int!){vote(postId:$postId value:$value)}'
};

export const follow: Question = {
	name: 'follow',
	at: ['follow'],
	change: true,
	text: 'mutation follow($userId:ID!){follow(userId:$userId){...UserCard}}fragment UserCard on User{id nickname url avatar verified}'
};

export const unfollow: Question = {
	name: 'unfollow',
	at: ['unfollow'],
	change: true,
	text: 'mutation unfollow($userId:ID!){unfollow(userId:$userId){...UserCard}}fragment UserCard on User{id nickname url avatar verified}'
};
