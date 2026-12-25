// Generated from the schema. Do not edit.

/** One page of a list. `next` is where the one after it starts; `null` on the last. */
export type Page<T> = {
	nodes: T[];
	next: string | null;
};

/**
 * Whom an anime is for.
 *
 * `G`: Everybody.
 *
 * `PG`: Children, with a parent.
 *
 * `PG_13`: 13 and older.
 *
 * `R`: 17 and older.
 *
 * `R_PLUS`: 17 and older, with nudity.
 *
 * `RX`: 18 and older.
 */
export type AgeRating =
	| 'G'
	| 'PG'
	| 'PG_13'
	| 'R'
	| 'R_PLUS'
	| 'RX'
	| (string & {});

/**
 * Where an anime is in its run.
 */
export type AiringStatus =
	| 'ANNOUNCED'
	| 'ONGOING'
	| 'RELEASED'
	| (string & {});

/**
 * What kind of anime it is.
 */
export type AnimeKind =
	| 'TV'
	| 'MOVIE'
	| 'OVA'
	| 'ONA'
	| 'SPECIAL'
	| 'TV_SPECIAL'
	| 'MUSIC'
	| 'OTHER'
	| (string & {});

/**
 * The order of the catalogue.
 *
 * `POPULAR`: The most watched first.
 *
 * `SCORE`: The best scored first.
 *
 * `NEWEST`: The newest first.
 *
 * `TRENDING`: What people are watching now.
 */
export type AnimeSort =
	| 'POPULAR'
	| 'SCORE'
	| 'NEWEST'
	| 'TRENDING'
	| (string & {});

/**
 * What kind of file it is.
 */
export type AttachmentKind =
	| 'IMAGE'
	| 'VIDEO'
	| 'AUDIO'
	| 'FILE'
	| (string & {});

/**
 * The language of a name or a text. What is missing in it comes in another.
 */
export type Lang =
	| 'EN'
	| 'RU'
	| 'UK'
	| 'UZ'
	| 'JA'
	| (string & {});

/**
 * The order of a list.
 *
 * `ARRANGED`: The way its owner arranged it.
 *
 * `NEWEST`: The latest added first.
 *
 * `OLDEST`: The first added first.
 *
 * `SCORE`: The best scored first.
 */
export type ListSort =
	| 'ARRANGED'
	| 'NEWEST'
	| 'OLDEST'
	| 'SCORE'
	| (string & {});

/**
 * What an anime is under on somebody's list.
 */
export type WatchStatus =
	| 'PLANNED'
	| 'WATCHING'
	| 'PAUSED'
	| 'DONE'
	| 'DROPPED'
	| (string & {});

/**
 * An episode on the schedule.
 */
export type Airing = {
	episode: number;
	/** The day it airs, in UTC. */
	date: string;
	/** The moment it airs. `null` when only the day is known. */
	at: string | null;
	/** It has aired already. */
	aired: boolean;
	/** It can be watched on Acyka already. */
	available: boolean;
	anime: AnimeCard | null;
};

/**
 * Everything about one anime that is not a list of its own.
 */
export type Anime = {
	id: string;
	/** Its number on Shikimori, and in its address on acyka.cc. */
	shikimoriId: number;
	/** Its page on acyka.cc. */
	url: string;
	/** The name to show, in the language you ask for. */
	name: string;
	/** The other name, to show under the first. Never the same text twice. */
	originalName: string | null;
	poster: string | null;
	kind: AnimeKind;
	status: AiringStatus | null;
	/** The year it began. */
	year: number | null;
	/** How many episodes it has. `null` when nobody knows yet. */
	episodes: number | null;
	/** It is for adults only. People who have not switched 18+ on never get these. */
	adult: boolean;
	score: Score;
	/** Every name it has. */
	names: AnimeNames;
	description: string | null;
	airedFrom: string | null;
	airedTo: string | null;
	/** How long one episode is, in minutes. */
	episodeMinutes: number | null;
	ageRating: AgeRating | null;
	genres: string[];
	studios: string[];
	screenshots: string[];
};

/**
 * An anime as a list shows it.
 */
export type AnimeCard = {
	id: string;
	/** Its number on Shikimori, and in its address on acyka.cc. */
	shikimoriId: number;
	/** Its page on acyka.cc. */
	url: string;
	/** The name to show, in the language you ask for. */
	name: string;
	/** The other name, to show under the first. Never the same text twice. */
	originalName: string | null;
	poster: string | null;
	kind: AnimeKind;
	status: AiringStatus | null;
	/** The year it began. */
	year: number | null;
	/** How many episodes it has. `null` when nobody knows yet. */
	episodes: number | null;
	/** It is for adults only. People who have not switched 18+ on never get these. */
	adult: boolean;
	score: Score;
};

/**
 * A list of anime, with an owner and sometimes with members.
 */
export type AnimeList = {
	id: string;
	/** The last part of its address. */
	code: string;
	/** Its page on acyka.cc. */
	url: string;
	/** `null` when nobody has named it: show it as its status. */
	name: string | null;
	/** The status everything in it has. `null` for a list that is not about one. */
	status: WatchStatus | null;
	/** `#RRGGBB`. */
	color: string;
	cover: string | null;
	/** The three newest posters. */
	posters: string[];
	public: boolean;
	/** How many anime are in it. */
	size: number;
	about: string;
	createdAt: string;
	updatedAt: string;
	/** How many people keep it saved. */
	saves: number;
	/** The eight genres most of it is, by the English names `genres` gives. */
	genres: string[];
	commentCount: number;
	owner: UserCard;
	/** What the reader may do here. */
	rights: ListRights;
	/** Its named parts, in order. */
	groups: ListGroup[];
};

/**
 * A list as a page of lists shows it.
 */
export type AnimeListCard = {
	id: string;
	/** The last part of its address. */
	code: string;
	/** Its page on acyka.cc. */
	url: string;
	/** `null` when nobody has named it: show it as its status. */
	name: string | null;
	/** The status everything in it has. `null` for a list that is not about one. */
	status: WatchStatus | null;
	/** `#RRGGBB`. */
	color: string;
	cover: string | null;
	/** The three newest posters. */
	posters: string[];
	public: boolean;
	/** How many anime are in it. */
	size: number;
};

/**
 * Every name an anime has.
 */
export type AnimeNames = {
	english: string | null;
	romaji: string | null;
	native: string | null;
	russian: string | null;
	synonyms: string[];
};

/**
 * Somebody scored an anime, or took the score back. The `data` of
 * `anime.rated`.
 */
export type AnimeRated = {
	/** The person's `id`, not their nickname. */
	userId: string;
	/** The anime's `id`, as an answer gave it. */
	animeId: string;
	/** Its number on Shikimori. */
	shikimoriId: number;
	/** From 1 to 10. `null` when it was taken back. */
	score: number | null;
};

/**
 * An anime somebody is in or worked on.
 */
export type Appearance = {
	/** What they were there: Main, Supporting, Director. */
	roles: string[];
	anime: AnimeCard;
};

/**
 * A file sent with a post.
 */
export type Attachment = {
	/** `null` for a kind this schema has no word for. */
	kind: AttachmentKind | null;
	url: string;
	/** The name it was sent under. */
	name: string | null;
	/** Its size in bytes. */
	bytes: number;
	mime: string;
	/** In pixels. `null` for what is not a picture or a video. */
	width: number | null;
	height: number | null;
	/** How long it plays, in milliseconds. */
	durationMs: number | null;
};

/**
 * Somebody in an anime.
 */
export type Character = {
	id: string;
	shikimoriId: number;
	/** Their page on acyka.cc. */
	url: string;
	name: string;
	originalName: string | null;
	poster: string | null;
	/** How many anime they are in. */
	animeCount: number;
	/** Everybody who voiced them, the Japanese voice first. */
	voices: Voice[];
};

/**
 * A character as a list shows them.
 */
export type CharacterCard = {
	id: string;
	shikimoriId: number;
	/** Their page on acyka.cc. */
	url: string;
	name: string;
	originalName: string | null;
	poster: string | null;
};

/**
 * A character in one anime.
 */
export type CharacterCredit = {
	/** One of the main characters. */
	main: boolean;
	roles: string[];
	character: CharacterCard;
	/** Who voiced them in this anime, the Japanese voice first. */
	voices: Voice[];
};

/**
 * What somebody has about one anime: a status, an episode, a score.
 */
export type Entry = {
	/** `null` when it is under no status and only watched or scored. */
	status: WatchStatus | null;
	/** The last episode watched. 0 before the first. */
	episode: number;
	/** From 1 to 10. `null` until they score it. */
	score: number | null;
	rewatching: boolean;
	updatedAt: string;
	anime: AnimeCard;
};

/**
 * An episode has aired and can be watched on Acyka. It is about the catalogue,
 * so every application hears it. The `data` of `episode.aired`.
 */
export type EpisodeAired = {
	/** The anime's `id`, as an answer gave it. */
	animeId: string;
	/** Its number on Shikimori. */
	shikimoriId: number;
	/** The last episode watched. */
	episode: number;
};

/**
 * Frames from one episode.
 */
export type EpisodeFrames = {
	episode: number;
	frames: string[];
};

/**
 * Somebody started following somebody. The `data` of `follow.added`.
 */
export type FollowAdded = {
	/** Who follows. */
	userId: string;
	/** Whom they follow. */
	followedId: string;
};

/**
 * Somebody stopped following somebody. The `data` of `follow.removed`.
 */
export type FollowRemoved = {
	/** Who followed. */
	userId: string;
	/** Whom they followed. */
	followedId: string;
};

/**
 * One anime of a franchise.
 */
export type FranchiseEntry = {
	/** The one you asked about. */
	current: boolean;
	anime: AnimeCard;
};

/**
 * A named part of a list.
 */
export type ListGroup = {
	id: string;
	name: string;
	position: number;
};

/**
 * An anime in a list.
 */
export type ListItem = {
	/** Its place in that part. */
	position: number;
	/** The part of the list it is in. `null` when it is in none. */
	groupId: string | null;
	note: string | null;
	addedAt: string;
	anime: AnimeCard;
};

/**
 * Somebody put an anime in a list of theirs. The `data` of `list.item_added`.
 */
export type ListItemAdded = {
	/** Whose list it is. */
	userId: string;
	/** The `code` of the list. */
	listCode: string;
	/** The status the list is for. `null` for a list that is not about one. */
	status: WatchStatus | null;
	/** The anime's `id`, as an answer gave it. */
	animeId: string;
	/** Its number on Shikimori. */
	shikimoriId: number;
};

/**
 * Somebody took an anime out of a list of theirs. The `data` of
 * `list.item_removed`.
 */
export type ListItemRemoved = {
	/** Whose list it is. */
	userId: string;
	/** The `code` of the list. */
	listCode: string;
	/** The status the list is for. `null` for a list that is not about one. */
	status: WatchStatus | null;
	/** The anime's `id`, as an answer gave it. */
	animeId: string;
	/** Its number on Shikimori. */
	shikimoriId: number;
};

/**
 * What the reader may do to a list.
 */
export type ListRights = {
	owner: boolean;
	member: boolean;
	add: boolean;
	remove: boolean;
	arrange: boolean;
	edit: boolean;
};

/**
 * Somebody's lists in numbers.
 */
export type ListStats = {
	planned: number;
	watching: number;
	rewatching: number;
	paused: number;
	done: number;
	dropped: number;
	/** Episodes watched. */
	episodes: number;
	/** Minutes watched. */
	minutes: number;
	/** How many anime they scored. */
	rated: number;
	/** The average of their scores. `null` when they gave none. */
	averageScore: number | null;
};

/**
 * Somebody who made an anime or voiced a character.
 */
export type Person = {
	id: string;
	shikimoriId: number;
	/** Their page on acyka.cc. */
	url: string;
	name: string;
	originalName: string | null;
	poster: string | null;
	/** Their name in Japanese script. */
	nativeName: string | null;
	website: string | null;
	voiceActor: boolean;
	mangaka: boolean;
	producer: boolean;
	/** How many anime they worked on. */
	animeCount: number;
	/** How many characters they voiced. */
	roleCount: number;
};

/**
 * Somebody as a list shows them.
 */
export type PersonCard = {
	id: string;
	shikimoriId: number;
	/** Their page on acyka.cc. */
	url: string;
	name: string;
	originalName: string | null;
	poster: string | null;
};

/**
 * Something somebody wrote: on their timeline, about an anime, or under
 * another post.
 */
export type Post = {
	id: string;
	/** What is between two `||` is a spoiler: show it when it is asked for. */
	text: string;
	/** The episode it is about. */
	episode: number | null;
	createdAt: string;
	likes: number;
	/** Votes up less votes down. */
	score: number;
	/** The post it answers. */
	replyTo: string | null;
	/** How many answers it has. */
	replies: number;
	author: UserCard;
	/** The anime it is about. */
	anime: AnimeCard | null;
	/** Pictures, video and sound sent with it. */
	attachments: Attachment[];
};

/**
 * Somebody wrote a post. The `data` of `post.created`.
 */
export type PostCreated = {
	/** The person's `id`, not their nickname. */
	userId: string;
	/** The post's `id`. */
	postId: string;
	/** What to look for. */
	text: string;
	/** The anime it is about. */
	animeId: string | null;
	/** The episode it is about. */
	episode: number | null;
	/** The post it answers. */
	replyTo: string | null;
};

/**
 * An address somebody put on their page.
 */
export type ProfileLink = {
	/** Which site it is on: `github`, `telegram`, `site`. */
	service: string;
	/** Its address. Discord gives a page none, so there it is the name alone. */
	address: string;
	/** What they called it. */
	label: string | null;
};

/**
 * What people think of an anime, out of ten.
 */
export type Score = {
	/** The one number to show. `null` until there is something to count. */
	value: number | null;
	/** The average of the scores given on Acyka. */
	acyka: number | null;
	/** How many scores were given on Acyka. */
	votes: number;
	/** The score it has outside Acyka. */
	outside: number | null;
};

/**
 * What one text found.
 */
export type SearchResult = {
	text: string;
	/** The most watched first. */
	animes: AnimeCard[];
	characters: CharacterCard[];
	people: PersonCard[];
};

/**
 * Somebody's work on one anime.
 */
export type StaffCredit = {
	/** What they did: Director, Original Creator, Music. */
	roles: string[];
	person: PersonCard;
};

/**
 * Somebody's profile. What they keep to themselves is `null`.
 */
export type User = {
	id: string;
	nickname: string;
	/** Their page on acyka.cc. */
	url: string;
	avatar: string | null;
	/** Acyka has checked that they are who they say they are. */
	verified: boolean;
	/** Other names they go by. */
	otherNames: string[];
	banner: string | null;
	/** The line under their name. */
	bio: string | null;
	/** The longer text on their page. */
	about: string | null;
	joinedAt: string | null;
	followerCount: number | null;
	followingCount: number | null;
	/** The signed-in person follows them. `null` when there is nobody signed in. */
	followedByViewer: boolean | null;
	/** They follow the signed-in person. `null` when there is nobody signed in. */
	followsViewer: boolean | null;
	counts: UserCounts | null;
	/** The anime at the top of their page. */
	pinned: AnimeCard | null;
	/** Where else they are, in their order. */
	links: ProfileLink[];
};

/**
 * Somebody with an account, as a list shows them.
 */
export type UserCard = {
	id: string;
	nickname: string;
	/** Their page on acyka.cc. */
	url: string;
	avatar: string | null;
	/** Acyka has checked that they are who they say they are. */
	verified: boolean;
};

/**
 * How much somebody has on their lists.
 */
export type UserCounts = {
	animes: number;
	/** Episodes they have marked as watched. */
	episodes: number;
};

/**
 * The address of the person who signed in.
 */
export type ViewerEmail = {
	/** Where to write to them. `null` when they have none. */
	email: string | null;
	/** They have shown that the address is theirs. */
	emailVerified: boolean | null;
};

/**
 * Who speaks for a character, and in which language.
 */
export type Voice = {
	/** A language tag: `ja` for the original. `null` when nobody has said. */
	language: string | null;
	person: PersonCard;
};

/**
 * A character somebody voiced, and the anime it was in.
 */
export type VoicedRole = {
	character: CharacterCard;
	anime: AnimeCard;
};

/** What each webhook carries in its `data`, by the `type` it comes with. */
export type Events = {
	/** Needs `catalog:read`. */
	'episode.aired': EpisodeAired;
	/** Needs `lists:read`. */
	'list.item_added': ListItemAdded;
	/** Needs `lists:read`. */
	'list.item_removed': ListItemRemoved;
	/** Needs `lists:read`. */
	'anime.rated': AnimeRated;
	/** Needs `social:read`. */
	'post.created': PostCreated;
	/** Needs `social:read`. */
	'follow.added': FollowAdded;
	/** Needs `social:read`. */
	'follow.removed': FollowRemoved;
};

/** Every permission an application can be granted for this. */
export type Scope =
	| 'catalog:read'
	| 'email'
	| 'lists:read'
	| 'lists:write'
	| 'people:read'
	| 'profile'
	| 'social:read'
	| 'social:write'
	| 'openid'
	| 'offline_access';

export const SCOPES: readonly Scope[] = [
	'catalog:read',
	'email',
	'lists:read',
	'lists:write',
	'people:read',
	'profile',
	'social:read',
	'social:write',
	'openid',
	'offline_access'
] as const;
