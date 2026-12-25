// Generated from the schema. Do not edit.

import type { Core } from '../core.js';
import * as documents from './documents.js';
import type {
	AgeRating,
	Airing,
	AiringStatus,
	Anime,
	AnimeCard,
	AnimeKind,
	AnimeList,
	AnimeListCard,
	AnimeSort,
	Appearance,
	Character,
	CharacterCredit,
	Entry,
	EpisodeFrames,
	FranchiseEntry,
	Lang,
	ListItem,
	ListSort,
	ListStats,
	Page,
	Person,
	Post,
	SearchResult,
	StaffCredit,
	User,
	UserCard,
	ViewerEmail,
	VoicedRole,
	WatchStatus
} from './types.js';

/** What can be asked, one method to a question. `Acyka` is these and a way to hold a token. */
export class Methods {
	constructor(readonly core: Core) {}

	/**
	 * One anime, by its `id` or by its number on Shikimori. Give one of the two.
	 *
	 * @scope `catalog:read`
	 */
	anime(input?: {
		/** The thing's `id`, as an answer gave it. */
		id?: string;
		/** Its number on Shikimori, and in its address on acyka.cc. */
		shikimoriId?: number;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): Promise<Anime> {
		return this.core.ask(documents.anime, input);
	}

	/**
	 * The catalogue, a page at a time. Every filter narrows; without any it is
	 * everything, the most watched first.
	 *
	 * @scope `catalog:read`
	 */
	catalog(input?: {
		/** In any of its names. */
		text?: string;
		/** Any of these. */
		kinds?: AnimeKind[];
		/** Any of these. */
		statuses?: AiringStatus[];
		/** All of these, by the names `genres` gives. */
		genres?: string[];
		/** Any of these. */
		ageRatings?: AgeRating[];
		/** Scored this or better. */
		minScore?: number;
		/** From this year on. */
		yearFrom?: number;
		/** Up to this year. */
		yearTo?: number;
		/** Only those with a poster. */
		hasPoster?: boolean;
		/** Leave out Chinese animation. */
		hideDonghua?: boolean;
		/** Leave out 3D animation. */
		hideCgi?: boolean;
		/** What comes first. `POPULAR` when left out. */
		sort?: AnimeSort;
		/** How many, up to 100. `30` when left out. */
		first?: number;
		/** Where to go on from: the `next` of the page before. */
		after?: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): Promise<Page<AnimeCard>> {
		return this.core.ask(documents.catalog, input);
	}

	/** Every row of `catalog`, a page at a time. */
	async *catalogAll(input?: {
		/** In any of its names. */
		text?: string;
		/** Any of these. */
		kinds?: AnimeKind[];
		/** Any of these. */
		statuses?: AiringStatus[];
		/** All of these, by the names `genres` gives. */
		genres?: string[];
		/** Any of these. */
		ageRatings?: AgeRating[];
		/** Scored this or better. */
		minScore?: number;
		/** From this year on. */
		yearFrom?: number;
		/** Up to this year. */
		yearTo?: number;
		/** Only those with a poster. */
		hasPoster?: boolean;
		/** Leave out Chinese animation. */
		hideDonghua?: boolean;
		/** Leave out 3D animation. */
		hideCgi?: boolean;
		/** What comes first. `POPULAR` when left out. */
		sort?: AnimeSort;
		/** How many, up to 100. `30` when left out. */
		first?: number;
		/** Where to go on from: the `next` of the page before. */
		after?: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): AsyncGenerator<AnimeCard> {
		let after = input?.after;
		for (;;) {
			const page = await this.catalog({ ...input, first: input?.first ?? 50, after });
			yield* page.nodes;
			if (!page.next) return;
			after = page.next;
		}
	}

	/**
	 * How many anime `catalog` would go through with the same filters.
	 *
	 * @scope `catalog:read`
	 */
	animeCount(input?: {
		/** In any of its names. */
		text?: string;
		/** Any of these. */
		kinds?: AnimeKind[];
		/** Any of these. */
		statuses?: AiringStatus[];
		/** All of these, by the names `genres` gives. */
		genres?: string[];
		/** Any of these. */
		ageRatings?: AgeRating[];
		/** Scored this or better. */
		minScore?: number;
		/** From this year on. */
		yearFrom?: number;
		/** Up to this year. */
		yearTo?: number;
		/** Only those with a poster. */
		hasPoster?: boolean;
		/** Leave out Chinese animation. */
		hideDonghua?: boolean;
		/** Leave out 3D animation. */
		hideCgi?: boolean;
	}): Promise<number> {
		return this.core.ask(documents.animeCount, input);
	}

	/**
	 * Something to watch, picked at random. A new one every time.
	 *
	 * @scope `catalog:read`
	 */
	randomAnime(input?: {
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): Promise<Anime> {
		return this.core.ask(documents.randomAnime, input);
	}

	/**
	 * Every genre the catalogue has, by the names `catalog` takes.
	 *
	 * @scope `catalog:read`
	 */
	genres(input?: {
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): Promise<string[]> {
		return this.core.ask(documents.genres, input);
	}

	/**
	 * The episodes of the coming week, in the order they air.
	 *
	 * @scope `catalog:read`
	 */
	schedule(input?: {
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): Promise<Airing[]> {
		return this.core.ask(documents.schedule, input);
	}

	/**
	 * One text, looked for among anime, characters and people at once. People with
	 * an account are `searchUsers`.
	 *
	 * @scope `catalog:read`
	 */
	search(input: {
		/** What to look for. */
		text: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): Promise<SearchResult> {
		return this.core.ask(documents.search, input);
	}

	/**
	 * The characters of an anime, the main ones first, and who voiced them.
	 *
	 * @scope `catalog:read`
	 */
	animeCharacters(input: {
		/** The thing's `id`, as an answer gave it. */
		id: string;
		/** How many on a page, up to 100. `30` when left out. */
		first?: number;
		/** Where to go on from: the `next` of the page before. */
		after?: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): Promise<Page<CharacterCredit>> {
		return this.core.ask(documents.animeCharacters, input);
	}

	/** Every row of `animeCharacters`, a page at a time. */
	async *animeCharactersAll(input: {
		/** The thing's `id`, as an answer gave it. */
		id: string;
		/** How many on a page, up to 100. `30` when left out. */
		first?: number;
		/** Where to go on from: the `next` of the page before. */
		after?: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): AsyncGenerator<CharacterCredit> {
		let after = input?.after;
		for (;;) {
			const page = await this.animeCharacters({ ...input, first: input?.first ?? 50, after });
			yield* page.nodes;
			if (!page.next) return;
			after = page.next;
		}
	}

	/**
	 * Who made an anime, and what each of them did.
	 *
	 * @scope `catalog:read`
	 */
	animeStaff(input: {
		/** The thing's `id`, as an answer gave it. */
		id: string;
		/** How many on a page, up to 100. `30` when left out. */
		first?: number;
		/** Where to go on from: the `next` of the page before. */
		after?: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): Promise<Page<StaffCredit>> {
		return this.core.ask(documents.animeStaff, input);
	}

	/** Every row of `animeStaff`, a page at a time. */
	async *animeStaffAll(input: {
		/** The thing's `id`, as an answer gave it. */
		id: string;
		/** How many on a page, up to 100. `30` when left out. */
		first?: number;
		/** Where to go on from: the `next` of the page before. */
		after?: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): AsyncGenerator<StaffCredit> {
		let after = input?.after;
		for (;;) {
			const page = await this.animeStaff({ ...input, first: input?.first ?? 50, after });
			yield* page.nodes;
			if (!page.next) return;
			after = page.next;
		}
	}

	/**
	 * The whole franchise by year, this anime included.
	 *
	 * @scope `catalog:read`
	 */
	animeFranchise(input: {
		/** The thing's `id`, as an answer gave it. */
		id: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): Promise<FranchiseEntry[]> {
		return this.core.ask(documents.animeFranchise, input);
	}

	/**
	 * Up to twelve anime like this one, the closest first.
	 *
	 * @scope `catalog:read`
	 */
	similarAnime(input: {
		/** The thing's `id`, as an answer gave it. */
		id: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): Promise<AnimeCard[]> {
		return this.core.ask(documents.similarAnime, input);
	}

	/**
	 * Frames from each episode. Episodes without any are left out.
	 *
	 * @scope `catalog:read`
	 */
	episodeFrames(input: {
		/** The thing's `id`, as an answer gave it. */
		id: string;
	}): Promise<EpisodeFrames[]> {
		return this.core.ask(documents.episodeFrames, input);
	}

	/**
	 * One character, and everybody who voiced them.
	 *
	 * @scope `catalog:read`
	 */
	character(input: {
		/** The thing's `id`, as an answer gave it. */
		id: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): Promise<Character> {
		return this.core.ask(documents.character, input);
	}

	/**
	 * The anime a character is in, the most watched first.
	 *
	 * @scope `catalog:read`
	 */
	characterAnime(input: {
		/** The thing's `id`, as an answer gave it. */
		id: string;
		/** How many on a page, up to 100. `30` when left out. */
		first?: number;
		/** Where to go on from: the `next` of the page before. */
		after?: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): Promise<Page<Appearance>> {
		return this.core.ask(documents.characterAnime, input);
	}

	/** Every row of `characterAnime`, a page at a time. */
	async *characterAnimeAll(input: {
		/** The thing's `id`, as an answer gave it. */
		id: string;
		/** How many on a page, up to 100. `30` when left out. */
		first?: number;
		/** Where to go on from: the `next` of the page before. */
		after?: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): AsyncGenerator<Appearance> {
		let after = input?.after;
		for (;;) {
			const page = await this.characterAnime({ ...input, first: input?.first ?? 50, after });
			yield* page.nodes;
			if (!page.next) return;
			after = page.next;
		}
	}

	/**
	 * Somebody who made an anime or voiced a character.
	 *
	 * @scope `catalog:read`
	 */
	person(input: {
		/** The thing's `id`, as an answer gave it. */
		id: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): Promise<Person> {
		return this.core.ask(documents.person, input);
	}

	/**
	 * The anime somebody worked on, the most watched first, and as what.
	 *
	 * @scope `catalog:read`
	 */
	personAnime(input: {
		/** The thing's `id`, as an answer gave it. */
		id: string;
		/** How many on a page, up to 100. `30` when left out. */
		first?: number;
		/** Where to go on from: the `next` of the page before. */
		after?: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): Promise<Page<Appearance>> {
		return this.core.ask(documents.personAnime, input);
	}

	/** Every row of `personAnime`, a page at a time. */
	async *personAnimeAll(input: {
		/** The thing's `id`, as an answer gave it. */
		id: string;
		/** How many on a page, up to 100. `30` when left out. */
		first?: number;
		/** Where to go on from: the `next` of the page before. */
		after?: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): AsyncGenerator<Appearance> {
		let after = input?.after;
		for (;;) {
			const page = await this.personAnime({ ...input, first: input?.first ?? 50, after });
			yield* page.nodes;
			if (!page.next) return;
			after = page.next;
		}
	}

	/**
	 * The characters somebody voiced, and in what.
	 *
	 * @scope `catalog:read`
	 */
	personRoles(input: {
		/** The thing's `id`, as an answer gave it. */
		id: string;
		/** How many on a page, up to 100. `30` when left out. */
		first?: number;
		/** Where to go on from: the `next` of the page before. */
		after?: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): Promise<Page<VoicedRole>> {
		return this.core.ask(documents.personRoles, input);
	}

	/** Every row of `personRoles`, a page at a time. */
	async *personRolesAll(input: {
		/** The thing's `id`, as an answer gave it. */
		id: string;
		/** How many on a page, up to 100. `30` when left out. */
		first?: number;
		/** Where to go on from: the `next` of the page before. */
		after?: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): AsyncGenerator<VoicedRole> {
		let after = input?.after;
		for (;;) {
			const page = await this.personRoles({ ...input, first: input?.first ?? 50, after });
			yield* page.nodes;
			if (!page.next) return;
			after = page.next;
		}
	}

	/**
	 * The person who signed in to your application.
	 *
	 * @scope `profile` or `social:read`
	 */
	viewer(input?: {
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): Promise<User> {
		return this.core.ask(documents.viewer, input);
	}

	/**
	 * Where to write to them, and whether they have shown that the address is
	 * theirs.
	 *
	 * @scope `email`
	 */
	viewerEmail(): Promise<ViewerEmail> {
		return this.core.ask(documents.viewerEmail);
	}

	/**
	 * Every list they own or are a member of, the private ones too.
	 *
	 * @scope `lists:read`
	 */
	viewerLists(): Promise<AnimeListCard[]> {
		return this.core.ask(documents.viewerLists);
	}

	/**
	 * Other people's lists they keep saved, the latest saved first.
	 *
	 * @scope `lists:read`
	 */
	viewerSavedLists(): Promise<AnimeListCard[]> {
		return this.core.ask(documents.viewerSavedLists);
	}

	/**
	 * The anime they keep, the latest change first: everything, or one status.
	 *
	 * @scope `lists:read`
	 */
	viewerAnime(input?: {
		/** The status it is under. */
		status?: WatchStatus;
		/** How many on a page, up to 100. `30` when left out. */
		first?: number;
		/** Where to go on from: the `next` of the page before. */
		after?: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): Promise<Page<Entry>> {
		return this.core.ask(documents.viewerAnime, input);
	}

	/** Every row of `viewerAnime`, a page at a time. */
	async *viewerAnimeAll(input?: {
		/** The status it is under. */
		status?: WatchStatus;
		/** How many on a page, up to 100. `30` when left out. */
		first?: number;
		/** Where to go on from: the `next` of the page before. */
		after?: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): AsyncGenerator<Entry> {
		let after = input?.after;
		for (;;) {
			const page = await this.viewerAnime({ ...input, first: input?.first ?? 50, after });
			yield* page.nodes;
			if (!page.next) return;
			after = page.next;
		}
	}

	/**
	 * What they have about one anime: a status, an episode, a score. Nothing when
	 * there is none of it.
	 *
	 * @scope `lists:read`
	 */
	viewerEntry(input: {
		/** The anime's `id`, as an answer gave it. */
		animeId: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): Promise<Entry | null> {
		return this.core.ask(documents.viewerEntry, input);
	}

	/**
	 * What they wrote, the newest first.
	 *
	 * @scope `social:read`
	 */
	viewerPosts(input?: {
		/** How many on a page, up to 100. `30` when left out. */
		first?: number;
		/** Where to go on from: the `next` of the page before. */
		after?: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): Promise<Page<Post>> {
		return this.core.ask(documents.viewerPosts, input);
	}

	/** Every row of `viewerPosts`, a page at a time. */
	async *viewerPostsAll(input?: {
		/** How many on a page, up to 100. `30` when left out. */
		first?: number;
		/** Where to go on from: the `next` of the page before. */
		after?: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): AsyncGenerator<Post> {
		let after = input?.after;
		for (;;) {
			const page = await this.viewerPosts({ ...input, first: input?.first ?? 50, after });
			yield* page.nodes;
			if (!page.next) return;
			after = page.next;
		}
	}

	/**
	 * What the people they follow wrote, the newest first.
	 *
	 * @scope `social:read`
	 */
	viewerFeed(input?: {
		/** How many on a page, up to 100. `30` when left out. */
		first?: number;
		/** Where to go on from: the `next` of the page before. */
		after?: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): Promise<Page<Post>> {
		return this.core.ask(documents.viewerFeed, input);
	}

	/** Every row of `viewerFeed`, a page at a time. */
	async *viewerFeedAll(input?: {
		/** How many on a page, up to 100. `30` when left out. */
		first?: number;
		/** Where to go on from: the `next` of the page before. */
		after?: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): AsyncGenerator<Post> {
		let after = input?.after;
		for (;;) {
			const page = await this.viewerFeed({ ...input, first: input?.first ?? 50, after });
			yield* page.nodes;
			if (!page.next) return;
			after = page.next;
		}
	}

	/**
	 * How they voted on a post: 1, -1, or 0.
	 *
	 * @scope `social:read`
	 */
	viewerVote(input: {
		/** The post's `id`. */
		postId: string;
	}): Promise<number> {
		return this.core.ask(documents.viewerVote, input);
	}

	/**
	 * Put an anime under a status, or take it out from under one with `null`. The
	 * episode and the score stay.
	 *
	 * @scope `lists:write`
	 */
	setStatus(input: {
		/** The anime's `id`, as an answer gave it. */
		animeId: string;
		/** It has to be written, even when it is `null`. */
		status: WatchStatus | null;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): Promise<Entry> {
		return this.core.ask(documents.setStatus, input);
	}

	/**
	 * Say which episode the person has watched up to. The first episode of an
	 * anime with no status, or a planned one, makes it `WATCHING`.
	 *
	 * @scope `lists:write`
	 */
	setProgress(input: {
		/** The anime's `id`, as an answer gave it. */
		animeId: string;
		/** The last episode watched. */
		episode: number;
		/** Whether they have seen it before. */
		rewatching?: boolean;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): Promise<Entry> {
		return this.core.ask(documents.setProgress, input);
	}

	/**
	 * Score an anime from 1 to 10, or take the score back with `null`.
	 *
	 * @scope `lists:write`
	 */
	rate(input: {
		/** The anime's `id`, as an answer gave it. */
		animeId: string;
		/** It has to be written, even when it is `null`. */
		score: number | null;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): Promise<Entry> {
		return this.core.ask(documents.rate, input);
	}

	/**
	 * A list by its `code`, the last part of its address. One you may not see is
	 * like one that does not exist.
	 *
	 * @scope `lists:read` or `people:read`
	 */
	list(input: {
		/** The last part of the list's address. */
		code: string;
	}): Promise<AnimeList> {
		return this.core.ask(documents.list, input);
	}

	/**
	 * What is in a list.
	 *
	 * @scope `lists:read` or `people:read`
	 */
	listItems(input: {
		/** The last part of the list's address. */
		code: string;
		/** What comes first. `ARRANGED` when left out. */
		sort?: ListSort;
		/** Only what has this in any of its names. */
		text?: string;
		/** How many on a page, up to 100. `30` when left out. */
		first?: number;
		/** Where to go on from: the `next` of the page before. */
		after?: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): Promise<Page<ListItem>> {
		return this.core.ask(documents.listItems, input);
	}

	/** Every row of `listItems`, a page at a time. */
	async *listItemsAll(input: {
		/** The last part of the list's address. */
		code: string;
		/** What comes first. `ARRANGED` when left out. */
		sort?: ListSort;
		/** Only what has this in any of its names. */
		text?: string;
		/** How many on a page, up to 100. `30` when left out. */
		first?: number;
		/** Where to go on from: the `next` of the page before. */
		after?: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): AsyncGenerator<ListItem> {
		let after = input?.after;
		for (;;) {
			const page = await this.listItems({ ...input, first: input?.first ?? 50, after });
			yield* page.nodes;
			if (!page.next) return;
			after = page.next;
		}
	}

	/**
	 * What is said under a list, the newest first.
	 *
	 * @scope `people:read`
	 */
	listComments(input: {
		/** The last part of the list's address. */
		code: string;
		/** How many on a page, up to 100. `30` when left out. */
		first?: number;
		/** Where to go on from: the `next` of the page before. */
		after?: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): Promise<Page<Post>> {
		return this.core.ask(documents.listComments, input);
	}

	/** Every row of `listComments`, a page at a time. */
	async *listCommentsAll(input: {
		/** The last part of the list's address. */
		code: string;
		/** How many on a page, up to 100. `30` when left out. */
		first?: number;
		/** Where to go on from: the `next` of the page before. */
		after?: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): AsyncGenerator<Post> {
		let after = input?.after;
		for (;;) {
			const page = await this.listComments({ ...input, first: input?.first ?? 50, after });
			yield* page.nodes;
			if (!page.next) return;
			after = page.next;
		}
	}

	/**
	 * Make a list. It is private until it is made public.
	 *
	 * @scope `lists:write`
	 */
	createList(input?: {
		/** Without one it is shown as its status. */
		name?: string;
		/** The status everything in it will have. Leave it out for a list of your own kind. */
		status?: WatchStatus;
		/** `#RRGGBB`. Without one it gets the colour of its status. */
		color?: string;
	}): Promise<AnimeList> {
		return this.core.ask(documents.createList, input);
	}

	/**
	 * Change what a list is called, says and looks like, and who sees it. What is
	 * left out stays.
	 *
	 * @scope `lists:write`
	 */
	updateList(input: {
		/** The thing's `id`, as an answer gave it. */
		id: string;
		/** An empty text takes the name off. */
		name?: string;
		/** What it says about itself. */
		about?: string;
		/** `#RRGGBB`. */
		color?: string;
		/** Whether everybody may see it. */
		public?: boolean;
	}): Promise<AnimeList> {
		return this.core.ask(documents.updateList, input);
	}

	/**
	 * Delete a list with everything in it. Answers with its `id`.
	 *
	 * @scope `lists:write`
	 */
	deleteList(input: {
		/** The thing's `id`, as an answer gave it. */
		id: string;
	}): Promise<string> {
		return this.core.ask(documents.deleteList, input);
	}

	/**
	 * Put an anime in a list. When it is there already, only the note changes. An
	 * anime has one status, so putting it in a status list takes it out of the
	 * others.
	 *
	 * @scope `lists:write`
	 */
	addToList(input: {
		/** The list's `id`, not the `code` in its address. */
		listId: string;
		/** The anime's `id`, as an answer gave it. */
		animeId: string;
		/** A word about why it is there. */
		note?: string;
	}): Promise<AnimeList> {
		return this.core.ask(documents.addToList, input);
	}

	/**
	 * Take an anime out of a list. One that is not there is not an error.
	 *
	 * @scope `lists:write`
	 */
	removeFromList(input: {
		/** The list's `id`, not the `code` in its address. */
		listId: string;
		/** The anime's `id`, as an answer gave it. */
		animeId: string;
	}): Promise<AnimeList> {
		return this.core.ask(documents.removeFromList, input);
	}

	/**
	 * Keep somebody's list among the person's saved ones.
	 *
	 * @scope `lists:write`
	 */
	saveList(input: {
		/** The list's `id`, not the `code` in its address. */
		listId: string;
	}): Promise<AnimeList> {
		return this.core.ask(documents.saveList, input);
	}

	/**
	 * Take a list out of the saved ones. One that is not there is not an error.
	 *
	 * @scope `lists:write`
	 */
	unsaveList(input: {
		/** The list's `id`, not the `code` in its address. */
		listId: string;
	}): Promise<AnimeList> {
		return this.core.ask(documents.unsaveList, input);
	}

	/**
	 * Say something under a list, or about one anime in it. The owner may have
	 * closed it to answers.
	 *
	 * @scope `social:write`
	 */
	commentOnList(input: {
		/** The list's `id`, not the `code` in its address. */
		listId: string;
		/** What to say. */
		text: string;
		/** The anime's `id`, as an answer gave it. */
		animeId?: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): Promise<Post> {
		return this.core.ask(documents.commentOnList, input);
	}

	/**
	 * Somebody's profile, by any name they go by.
	 *
	 * @scope `people:read`
	 */
	user(input: {
		/** Any name they go by. */
		nickname: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): Promise<User> {
		return this.core.ask(documents.user, input);
	}

	/**
	 * People with an account whose name has this text in it.
	 *
	 * @scope `catalog:read` and `people:read`
	 */
	searchUsers(input: {
		/** What to look for. */
		text: string;
		/** How many on a page, up to 100. `4` when left out. */
		first?: number;
	}): Promise<UserCard[]> {
		return this.core.ask(documents.searchUsers, input);
	}

	/**
	 * Somebody's lists in numbers. Nothing when they keep them to themselves.
	 *
	 * @scope `people:read`
	 */
	userStats(input: {
		/** Any name they go by. */
		nickname: string;
	}): Promise<ListStats | null> {
		return this.core.ask(documents.userStats, input);
	}

	/**
	 * Somebody's lists that you may see, in the order they keep them.
	 *
	 * @scope `people:read`
	 */
	userLists(input: {
		/** Any name they go by. */
		nickname: string;
		/** How many on a page, up to 100. `30` when left out. */
		first?: number;
		/** Where to go on from: the `next` of the page before. */
		after?: string;
	}): Promise<Page<AnimeListCard>> {
		return this.core.ask(documents.userLists, input);
	}

	/** Every row of `userLists`, a page at a time. */
	async *userListsAll(input: {
		/** Any name they go by. */
		nickname: string;
		/** How many on a page, up to 100. `30` when left out. */
		first?: number;
		/** Where to go on from: the `next` of the page before. */
		after?: string;
	}): AsyncGenerator<AnimeListCard> {
		let after = input?.after;
		for (;;) {
			const page = await this.userLists({ ...input, first: input?.first ?? 50, after });
			yield* page.nodes;
			if (!page.next) return;
			after = page.next;
		}
	}

	/**
	 * Who follows somebody, the newest first. Refused when they hide it.
	 *
	 * @scope `people:read`
	 */
	userFollowers(input: {
		/** Any name they go by. */
		nickname: string;
		/** How many on a page, up to 100. `30` when left out. */
		first?: number;
		/** Where to go on from: the `next` of the page before. */
		after?: string;
	}): Promise<Page<UserCard>> {
		return this.core.ask(documents.userFollowers, input);
	}

	/** Every row of `userFollowers`, a page at a time. */
	async *userFollowersAll(input: {
		/** Any name they go by. */
		nickname: string;
		/** How many on a page, up to 100. `30` when left out. */
		first?: number;
		/** Where to go on from: the `next` of the page before. */
		after?: string;
	}): AsyncGenerator<UserCard> {
		let after = input?.after;
		for (;;) {
			const page = await this.userFollowers({ ...input, first: input?.first ?? 50, after });
			yield* page.nodes;
			if (!page.next) return;
			after = page.next;
		}
	}

	/**
	 * Whom somebody follows, the newest first. Refused when they hide it.
	 *
	 * @scope `people:read`
	 */
	userFollowing(input: {
		/** Any name they go by. */
		nickname: string;
		/** How many on a page, up to 100. `30` when left out. */
		first?: number;
		/** Where to go on from: the `next` of the page before. */
		after?: string;
	}): Promise<Page<UserCard>> {
		return this.core.ask(documents.userFollowing, input);
	}

	/** Every row of `userFollowing`, a page at a time. */
	async *userFollowingAll(input: {
		/** Any name they go by. */
		nickname: string;
		/** How many on a page, up to 100. `30` when left out. */
		first?: number;
		/** Where to go on from: the `next` of the page before. */
		after?: string;
	}): AsyncGenerator<UserCard> {
		let after = input?.after;
		for (;;) {
			const page = await this.userFollowing({ ...input, first: input?.first ?? 50, after });
			yield* page.nodes;
			if (!page.next) return;
			after = page.next;
		}
	}

	/**
	 * What people wrote, the newest first: everybody, one person, or about one
	 * anime. Give at most one of the two. Answers are in `replies`.
	 *
	 * @scope `people:read` or `social:read`
	 */
	posts(input?: {
		/** By any name they go by. */
		author?: string;
		/** The anime's `id`, as an answer gave it. */
		animeId?: string;
		/** How many on a page, up to 100. `30` when left out. */
		first?: number;
		/** Where to go on from: the `next` of the page before. */
		after?: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): Promise<Page<Post>> {
		return this.core.ask(documents.posts, input);
	}

	/** Every row of `posts`, a page at a time. */
	async *postsAll(input?: {
		/** By any name they go by. */
		author?: string;
		/** The anime's `id`, as an answer gave it. */
		animeId?: string;
		/** How many on a page, up to 100. `30` when left out. */
		first?: number;
		/** Where to go on from: the `next` of the page before. */
		after?: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): AsyncGenerator<Post> {
		let after = input?.after;
		for (;;) {
			const page = await this.posts({ ...input, first: input?.first ?? 50, after });
			yield* page.nodes;
			if (!page.next) return;
			after = page.next;
		}
	}

	/**
	 * One post. One that is gone, or that you may not see, is like one that never
	 * was.
	 *
	 * @scope `people:read` or `social:read`
	 */
	post(input: {
		/** The thing's `id`, as an answer gave it. */
		id: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): Promise<Post> {
		return this.core.ask(documents.post, input);
	}

	/**
	 * The answers under a post, the newest first.
	 *
	 * @scope `people:read` or `social:read`
	 */
	replies(input: {
		/** The post's `id`. */
		postId: string;
		/** How many on a page, up to 100. `30` when left out. */
		first?: number;
		/** Where to go on from: the `next` of the page before. */
		after?: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): Promise<Page<Post>> {
		return this.core.ask(documents.replies, input);
	}

	/** Every row of `replies`, a page at a time. */
	async *repliesAll(input: {
		/** The post's `id`. */
		postId: string;
		/** How many on a page, up to 100. `30` when left out. */
		first?: number;
		/** Where to go on from: the `next` of the page before. */
		after?: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): AsyncGenerator<Post> {
		let after = input?.after;
		for (;;) {
			const page = await this.replies({ ...input, first: input?.first ?? 50, after });
			yield* page.nodes;
			if (!page.next) return;
			after = page.next;
		}
	}

	/**
	 * Posts that have this text in them, the newest first.
	 *
	 * @scope `catalog:read` and `people:read` or `catalog:read` and `social:read`
	 */
	searchPosts(input: {
		/** What to look for. */
		text: string;
		/** How many on a page, up to 100. `3` when left out. */
		first?: number;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): Promise<Post[]> {
		return this.core.ask(documents.searchPosts, input);
	}

	/**
	 * Write a post: on the person's timeline, about an anime, or under another
	 * post.
	 *
	 * @scope `social:write`
	 */
	createPost(input: {
		/** What to look for. */
		text: string;
		/** The anime it is about. */
		animeId?: string;
		/** The episode it is about. */
		episode?: number;
		/** The post it answers. */
		replyTo?: string;
		/** The language of names and texts. `EN` when left out. */
		lang?: Lang;
	}): Promise<Post> {
		return this.core.ask(documents.createPost, input);
	}

	/**
	 * Delete a post of the person's own. Answers with its `id`.
	 *
	 * @scope `social:write`
	 */
	deletePost(input: {
		/** The thing's `id`, as an answer gave it. */
		id: string;
	}): Promise<string> {
		return this.core.ask(documents.deletePost, input);
	}

	/**
	 * Vote on a post: 1 is up, -1 is down, 0 takes the vote back. Answers with the
	 * vote.
	 *
	 * @scope `social:write`
	 */
	vote(input: {
		/** The post's `id`. */
		postId: string;
		/** 1, -1 or 0. */
		value: number;
	}): Promise<number> {
		return this.core.ask(documents.vote, input);
	}

	/**
	 * Follow somebody. Following them already is not an error.
	 *
	 * @scope `social:write`
	 */
	follow(input: {
		/** The person's `id`, not their nickname. */
		userId: string;
	}): Promise<UserCard> {
		return this.core.ask(documents.follow, input);
	}

	/**
	 * Stop following somebody. Not following them is not an error.
	 *
	 * @scope `social:write`
	 */
	unfollow(input: {
		/** The person's `id`, not their nickname. */
		userId: string;
	}): Promise<UserCard> {
		return this.core.ask(documents.unfollow, input);
	}
}
