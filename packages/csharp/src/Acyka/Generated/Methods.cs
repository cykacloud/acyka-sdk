// Generated from the schema. Do not edit.

using System.Runtime.CompilerServices;

namespace Acyka;

public sealed partial class AcykaClient
{
    /// <summary>
    /// One anime, by its <c>id</c> or by its number on Shikimori. Give one of the two.
    /// </summary>
    /// <param name="id">The thing's <c>id</c>, as an answer gave it.</param>
    /// <param name="shikimoriId">Its number on Shikimori, and in its address on acyka.cc.</param>
    /// <param name="lang">The language of names and texts. <c>EN</c> when left out.</param>
    /// <remarks>Needs <c>catalog:read</c>.</remarks>
    public Task<Anime> AnimeAsync(
        string? id = null,
        int? shikimoriId = null,
        Lang? lang = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<Anime>(Documents.Anime, [("id", id), ("shikimoriId", shikimoriId), ("lang", lang)], cancellationToken);

    /// <summary>
    /// The catalogue, a page at a time. Every filter narrows; without any it is
    /// everything, the most watched first.
    /// </summary>
    /// <param name="text">In any of its names.</param>
    /// <param name="kinds">Any of these.</param>
    /// <param name="statuses">Any of these.</param>
    /// <param name="genres">All of these, by the names <c>genres</c> gives.</param>
    /// <param name="ageRatings">Any of these.</param>
    /// <param name="minScore">Scored this or better.</param>
    /// <param name="yearFrom">From this year on.</param>
    /// <param name="yearTo">Up to this year.</param>
    /// <param name="hasPoster">Only those with a poster.</param>
    /// <param name="hideDonghua">Leave out Chinese animation.</param>
    /// <param name="hideCgi">Leave out 3D animation.</param>
    /// <param name="sort">What comes first. <c>POPULAR</c> when left out.</param>
    /// <param name="first">How many, up to 100. <c>30</c> when left out.</param>
    /// <param name="after">Where to go on from: the <c>next</c> of the page before.</param>
    /// <param name="lang">The language of names and texts. <c>EN</c> when left out.</param>
    /// <remarks>Needs <c>catalog:read</c>.</remarks>
    public Task<Page<AnimeCard>> CatalogAsync(
        string? text = null,
        IReadOnlyList<AnimeKind>? kinds = null,
        IReadOnlyList<AiringStatus>? statuses = null,
        IReadOnlyList<string>? genres = null,
        IReadOnlyList<AgeRating>? ageRatings = null,
        double? minScore = null,
        int? yearFrom = null,
        int? yearTo = null,
        bool? hasPoster = null,
        bool? hideDonghua = null,
        bool? hideCgi = null,
        AnimeSort? sort = null,
        int? first = null,
        string? after = null,
        Lang? lang = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<Page<AnimeCard>>(Documents.Catalog, [("text", text), ("kinds", kinds), ("statuses", statuses), ("genres", genres), ("ageRatings", ageRatings), ("minScore", minScore), ("yearFrom", yearFrom), ("yearTo", yearTo), ("hasPoster", hasPoster), ("hideDonghua", hideDonghua), ("hideCgi", hideCgi), ("sort", sort), ("first", first), ("after", after), ("lang", lang)], cancellationToken);

    /// <summary>Every row of <see cref="CatalogAsync"/>, a page at a time.</summary>
    public async IAsyncEnumerable<AnimeCard> CatalogAllAsync(
        string? text = null,
        IReadOnlyList<AnimeKind>? kinds = null,
        IReadOnlyList<AiringStatus>? statuses = null,
        IReadOnlyList<string>? genres = null,
        IReadOnlyList<AgeRating>? ageRatings = null,
        double? minScore = null,
        int? yearFrom = null,
        int? yearTo = null,
        bool? hasPoster = null,
        bool? hideDonghua = null,
        bool? hideCgi = null,
        AnimeSort? sort = null,
        int? first = null,
        string? after = null,
        Lang? lang = null,
        [EnumeratorCancellation] CancellationToken cancellationToken = default)
    {
        do
        {
            var page = await CatalogAsync(
                text: text,
                kinds: kinds,
                statuses: statuses,
                genres: genres,
                ageRatings: ageRatings,
                minScore: minScore,
                yearFrom: yearFrom,
                yearTo: yearTo,
                hasPoster: hasPoster,
                hideDonghua: hideDonghua,
                hideCgi: hideCgi,
                sort: sort,
                first: first ?? 50,
                after: after,
                lang: lang,
                cancellationToken: cancellationToken).ConfigureAwait(false);
            foreach (var row in page)
            {
                yield return row;
            }
            after = page.Next;
        }
        while (after is not null);
    }

    /// <summary>
    /// How many anime <c>catalog</c> would go through with the same filters.
    /// </summary>
    /// <param name="text">In any of its names.</param>
    /// <param name="kinds">Any of these.</param>
    /// <param name="statuses">Any of these.</param>
    /// <param name="genres">All of these, by the names <c>genres</c> gives.</param>
    /// <param name="ageRatings">Any of these.</param>
    /// <param name="minScore">Scored this or better.</param>
    /// <param name="yearFrom">From this year on.</param>
    /// <param name="yearTo">Up to this year.</param>
    /// <param name="hasPoster">Only those with a poster.</param>
    /// <param name="hideDonghua">Leave out Chinese animation.</param>
    /// <param name="hideCgi">Leave out 3D animation.</param>
    /// <remarks>Needs <c>catalog:read</c>.</remarks>
    public Task<int> AnimeCountAsync(
        string? text = null,
        IReadOnlyList<AnimeKind>? kinds = null,
        IReadOnlyList<AiringStatus>? statuses = null,
        IReadOnlyList<string>? genres = null,
        IReadOnlyList<AgeRating>? ageRatings = null,
        double? minScore = null,
        int? yearFrom = null,
        int? yearTo = null,
        bool? hasPoster = null,
        bool? hideDonghua = null,
        bool? hideCgi = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<int>(Documents.AnimeCount, [("text", text), ("kinds", kinds), ("statuses", statuses), ("genres", genres), ("ageRatings", ageRatings), ("minScore", minScore), ("yearFrom", yearFrom), ("yearTo", yearTo), ("hasPoster", hasPoster), ("hideDonghua", hideDonghua), ("hideCgi", hideCgi)], cancellationToken);

    /// <summary>
    /// Something to watch, picked at random. A new one every time.
    /// </summary>
    /// <param name="lang">The language of names and texts. <c>EN</c> when left out.</param>
    /// <remarks>Needs <c>catalog:read</c>.</remarks>
    public Task<Anime> RandomAnimeAsync(Lang? lang = null, CancellationToken cancellationToken = default) =>
        Core.AskAsync<Anime>(Documents.RandomAnime, [("lang", lang)], cancellationToken);

    /// <summary>
    /// Every genre the catalogue has, by the names <c>catalog</c> takes.
    /// </summary>
    /// <param name="lang">The language of names and texts. <c>EN</c> when left out.</param>
    /// <remarks>Needs <c>catalog:read</c>.</remarks>
    public Task<IReadOnlyList<string>> GenresAsync(Lang? lang = null, CancellationToken cancellationToken = default) =>
        Core.AskAsync<IReadOnlyList<string>>(Documents.Genres, [("lang", lang)], cancellationToken);

    /// <summary>
    /// The episodes of the coming week, in the order they air.
    /// </summary>
    /// <param name="lang">The language of names and texts. <c>EN</c> when left out.</param>
    /// <remarks>Needs <c>catalog:read</c>.</remarks>
    public Task<IReadOnlyList<Airing>> ScheduleAsync(
        Lang? lang = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<IReadOnlyList<Airing>>(Documents.Schedule, [("lang", lang)], cancellationToken);

    /// <summary>
    /// One text, looked for among anime, characters and people at once. People with
    /// an account are <c>searchUsers</c>.
    /// </summary>
    /// <param name="text">What to look for.</param>
    /// <param name="lang">The language of names and texts. <c>EN</c> when left out.</param>
    /// <remarks>Needs <c>catalog:read</c>.</remarks>
    public Task<SearchResult> SearchAsync(
        string text,
        Lang? lang = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<SearchResult>(Documents.Search, [("text", text), ("lang", lang)], cancellationToken);

    /// <summary>
    /// The characters of an anime, the main ones first, and who voiced them.
    /// </summary>
    /// <param name="id">The thing's <c>id</c>, as an answer gave it.</param>
    /// <param name="first">How many on a page, up to 100. <c>30</c> when left out.</param>
    /// <param name="after">Where to go on from: the <c>next</c> of the page before.</param>
    /// <param name="lang">The language of names and texts. <c>EN</c> when left out.</param>
    /// <remarks>Needs <c>catalog:read</c>.</remarks>
    public Task<Page<CharacterCredit>> AnimeCharactersAsync(
        string id,
        int? first = null,
        string? after = null,
        Lang? lang = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<Page<CharacterCredit>>(Documents.AnimeCharacters, [("id", id), ("first", first), ("after", after), ("lang", lang)], cancellationToken);

    /// <summary>Every row of <see cref="AnimeCharactersAsync"/>, a page at a time.</summary>
    public async IAsyncEnumerable<CharacterCredit> AnimeCharactersAllAsync(
        string id,
        int? first = null,
        string? after = null,
        Lang? lang = null,
        [EnumeratorCancellation] CancellationToken cancellationToken = default)
    {
        do
        {
            var page = await AnimeCharactersAsync(
                id: id,
                first: first ?? 50,
                after: after,
                lang: lang,
                cancellationToken: cancellationToken).ConfigureAwait(false);
            foreach (var row in page)
            {
                yield return row;
            }
            after = page.Next;
        }
        while (after is not null);
    }

    /// <summary>
    /// Who made an anime, and what each of them did.
    /// </summary>
    /// <param name="id">The thing's <c>id</c>, as an answer gave it.</param>
    /// <param name="first">How many on a page, up to 100. <c>30</c> when left out.</param>
    /// <param name="after">Where to go on from: the <c>next</c> of the page before.</param>
    /// <param name="lang">The language of names and texts. <c>EN</c> when left out.</param>
    /// <remarks>Needs <c>catalog:read</c>.</remarks>
    public Task<Page<StaffCredit>> AnimeStaffAsync(
        string id,
        int? first = null,
        string? after = null,
        Lang? lang = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<Page<StaffCredit>>(Documents.AnimeStaff, [("id", id), ("first", first), ("after", after), ("lang", lang)], cancellationToken);

    /// <summary>Every row of <see cref="AnimeStaffAsync"/>, a page at a time.</summary>
    public async IAsyncEnumerable<StaffCredit> AnimeStaffAllAsync(
        string id,
        int? first = null,
        string? after = null,
        Lang? lang = null,
        [EnumeratorCancellation] CancellationToken cancellationToken = default)
    {
        do
        {
            var page = await AnimeStaffAsync(
                id: id,
                first: first ?? 50,
                after: after,
                lang: lang,
                cancellationToken: cancellationToken).ConfigureAwait(false);
            foreach (var row in page)
            {
                yield return row;
            }
            after = page.Next;
        }
        while (after is not null);
    }

    /// <summary>
    /// The whole franchise by year, this anime included.
    /// </summary>
    /// <param name="id">The thing's <c>id</c>, as an answer gave it.</param>
    /// <param name="lang">The language of names and texts. <c>EN</c> when left out.</param>
    /// <remarks>Needs <c>catalog:read</c>.</remarks>
    public Task<IReadOnlyList<FranchiseEntry>> AnimeFranchiseAsync(
        string id,
        Lang? lang = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<IReadOnlyList<FranchiseEntry>>(Documents.AnimeFranchise, [("id", id), ("lang", lang)], cancellationToken);

    /// <summary>
    /// Up to twelve anime like this one, the closest first.
    /// </summary>
    /// <param name="id">The thing's <c>id</c>, as an answer gave it.</param>
    /// <param name="lang">The language of names and texts. <c>EN</c> when left out.</param>
    /// <remarks>Needs <c>catalog:read</c>.</remarks>
    public Task<IReadOnlyList<AnimeCard>> SimilarAnimeAsync(
        string id,
        Lang? lang = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<IReadOnlyList<AnimeCard>>(Documents.SimilarAnime, [("id", id), ("lang", lang)], cancellationToken);

    /// <summary>
    /// Frames from each episode. Episodes without any are left out.
    /// </summary>
    /// <param name="id">The thing's <c>id</c>, as an answer gave it.</param>
    /// <remarks>Needs <c>catalog:read</c>.</remarks>
    public Task<IReadOnlyList<EpisodeFrames>> EpisodeFramesAsync(
        string id,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<IReadOnlyList<EpisodeFrames>>(Documents.EpisodeFrames, [("id", id)], cancellationToken);

    /// <summary>
    /// One character, and everybody who voiced them.
    /// </summary>
    /// <param name="id">The thing's <c>id</c>, as an answer gave it.</param>
    /// <param name="lang">The language of names and texts. <c>EN</c> when left out.</param>
    /// <remarks>Needs <c>catalog:read</c>.</remarks>
    public Task<Character> CharacterAsync(
        string id,
        Lang? lang = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<Character>(Documents.Character, [("id", id), ("lang", lang)], cancellationToken);

    /// <summary>
    /// The anime a character is in, the most watched first.
    /// </summary>
    /// <param name="id">The thing's <c>id</c>, as an answer gave it.</param>
    /// <param name="first">How many on a page, up to 100. <c>30</c> when left out.</param>
    /// <param name="after">Where to go on from: the <c>next</c> of the page before.</param>
    /// <param name="lang">The language of names and texts. <c>EN</c> when left out.</param>
    /// <remarks>Needs <c>catalog:read</c>.</remarks>
    public Task<Page<Appearance>> CharacterAnimeAsync(
        string id,
        int? first = null,
        string? after = null,
        Lang? lang = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<Page<Appearance>>(Documents.CharacterAnime, [("id", id), ("first", first), ("after", after), ("lang", lang)], cancellationToken);

    /// <summary>Every row of <see cref="CharacterAnimeAsync"/>, a page at a time.</summary>
    public async IAsyncEnumerable<Appearance> CharacterAnimeAllAsync(
        string id,
        int? first = null,
        string? after = null,
        Lang? lang = null,
        [EnumeratorCancellation] CancellationToken cancellationToken = default)
    {
        do
        {
            var page = await CharacterAnimeAsync(
                id: id,
                first: first ?? 50,
                after: after,
                lang: lang,
                cancellationToken: cancellationToken).ConfigureAwait(false);
            foreach (var row in page)
            {
                yield return row;
            }
            after = page.Next;
        }
        while (after is not null);
    }

    /// <summary>
    /// Somebody who made an anime or voiced a character.
    /// </summary>
    /// <param name="id">The thing's <c>id</c>, as an answer gave it.</param>
    /// <param name="lang">The language of names and texts. <c>EN</c> when left out.</param>
    /// <remarks>Needs <c>catalog:read</c>.</remarks>
    public Task<Person> PersonAsync(string id, Lang? lang = null, CancellationToken cancellationToken = default) =>
        Core.AskAsync<Person>(Documents.Person, [("id", id), ("lang", lang)], cancellationToken);

    /// <summary>
    /// The anime somebody worked on, the most watched first, and as what.
    /// </summary>
    /// <param name="id">The thing's <c>id</c>, as an answer gave it.</param>
    /// <param name="first">How many on a page, up to 100. <c>30</c> when left out.</param>
    /// <param name="after">Where to go on from: the <c>next</c> of the page before.</param>
    /// <param name="lang">The language of names and texts. <c>EN</c> when left out.</param>
    /// <remarks>Needs <c>catalog:read</c>.</remarks>
    public Task<Page<Appearance>> PersonAnimeAsync(
        string id,
        int? first = null,
        string? after = null,
        Lang? lang = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<Page<Appearance>>(Documents.PersonAnime, [("id", id), ("first", first), ("after", after), ("lang", lang)], cancellationToken);

    /// <summary>Every row of <see cref="PersonAnimeAsync"/>, a page at a time.</summary>
    public async IAsyncEnumerable<Appearance> PersonAnimeAllAsync(
        string id,
        int? first = null,
        string? after = null,
        Lang? lang = null,
        [EnumeratorCancellation] CancellationToken cancellationToken = default)
    {
        do
        {
            var page = await PersonAnimeAsync(
                id: id,
                first: first ?? 50,
                after: after,
                lang: lang,
                cancellationToken: cancellationToken).ConfigureAwait(false);
            foreach (var row in page)
            {
                yield return row;
            }
            after = page.Next;
        }
        while (after is not null);
    }

    /// <summary>
    /// The characters somebody voiced, and in what.
    /// </summary>
    /// <param name="id">The thing's <c>id</c>, as an answer gave it.</param>
    /// <param name="first">How many on a page, up to 100. <c>30</c> when left out.</param>
    /// <param name="after">Where to go on from: the <c>next</c> of the page before.</param>
    /// <param name="lang">The language of names and texts. <c>EN</c> when left out.</param>
    /// <remarks>Needs <c>catalog:read</c>.</remarks>
    public Task<Page<VoicedRole>> PersonRolesAsync(
        string id,
        int? first = null,
        string? after = null,
        Lang? lang = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<Page<VoicedRole>>(Documents.PersonRoles, [("id", id), ("first", first), ("after", after), ("lang", lang)], cancellationToken);

    /// <summary>Every row of <see cref="PersonRolesAsync"/>, a page at a time.</summary>
    public async IAsyncEnumerable<VoicedRole> PersonRolesAllAsync(
        string id,
        int? first = null,
        string? after = null,
        Lang? lang = null,
        [EnumeratorCancellation] CancellationToken cancellationToken = default)
    {
        do
        {
            var page = await PersonRolesAsync(
                id: id,
                first: first ?? 50,
                after: after,
                lang: lang,
                cancellationToken: cancellationToken).ConfigureAwait(false);
            foreach (var row in page)
            {
                yield return row;
            }
            after = page.Next;
        }
        while (after is not null);
    }

    /// <summary>
    /// The person who signed in to your application.
    /// </summary>
    /// <param name="lang">The language of names and texts. <c>EN</c> when left out.</param>
    /// <remarks>Needs <c>profile</c> or <c>social:read</c>.</remarks>
    public Task<User> ViewerAsync(Lang? lang = null, CancellationToken cancellationToken = default) =>
        Core.AskAsync<User>(Documents.Viewer, [("lang", lang)], cancellationToken);

    /// <summary>
    /// Where to write to them, and whether they have shown that the address is
    /// theirs.
    /// </summary>
    /// <remarks>Needs <c>email</c>.</remarks>
    public Task<ViewerEmail> ViewerEmailAsync(CancellationToken cancellationToken = default) =>
        Core.AskAsync<ViewerEmail>(Documents.ViewerEmail, [], cancellationToken);

    /// <summary>
    /// Every list they own or are a member of, the private ones too.
    /// </summary>
    /// <remarks>Needs <c>lists:read</c>.</remarks>
    public Task<IReadOnlyList<AnimeListCard>> ViewerListsAsync(CancellationToken cancellationToken = default) =>
        Core.AskAsync<IReadOnlyList<AnimeListCard>>(Documents.ViewerLists, [], cancellationToken);

    /// <summary>
    /// Other people's lists they keep saved, the latest saved first.
    /// </summary>
    /// <remarks>Needs <c>lists:read</c>.</remarks>
    public Task<IReadOnlyList<AnimeListCard>> ViewerSavedListsAsync(CancellationToken cancellationToken = default) =>
        Core.AskAsync<IReadOnlyList<AnimeListCard>>(Documents.ViewerSavedLists, [], cancellationToken);

    /// <summary>
    /// The anime they keep, the latest change first: everything, or one status.
    /// </summary>
    /// <param name="status">The status it is under.</param>
    /// <param name="first">How many on a page, up to 100. <c>30</c> when left out.</param>
    /// <param name="after">Where to go on from: the <c>next</c> of the page before.</param>
    /// <param name="lang">The language of names and texts. <c>EN</c> when left out.</param>
    /// <remarks>Needs <c>lists:read</c>.</remarks>
    public Task<Page<Entry>> ViewerAnimeAsync(
        WatchStatus? status = null,
        int? first = null,
        string? after = null,
        Lang? lang = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<Page<Entry>>(Documents.ViewerAnime, [("status", status), ("first", first), ("after", after), ("lang", lang)], cancellationToken);

    /// <summary>Every row of <see cref="ViewerAnimeAsync"/>, a page at a time.</summary>
    public async IAsyncEnumerable<Entry> ViewerAnimeAllAsync(
        WatchStatus? status = null,
        int? first = null,
        string? after = null,
        Lang? lang = null,
        [EnumeratorCancellation] CancellationToken cancellationToken = default)
    {
        do
        {
            var page = await ViewerAnimeAsync(
                status: status,
                first: first ?? 50,
                after: after,
                lang: lang,
                cancellationToken: cancellationToken).ConfigureAwait(false);
            foreach (var row in page)
            {
                yield return row;
            }
            after = page.Next;
        }
        while (after is not null);
    }

    /// <summary>
    /// What they have about one anime: a status, an episode, a score. Nothing when
    /// there is none of it.
    /// </summary>
    /// <param name="animeId">The anime's <c>id</c>, as an answer gave it.</param>
    /// <param name="lang">The language of names and texts. <c>EN</c> when left out.</param>
    /// <remarks>Needs <c>lists:read</c>.</remarks>
    public Task<Entry?> ViewerEntryAsync(
        string animeId,
        Lang? lang = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<Entry?>(Documents.ViewerEntry, [("animeId", animeId), ("lang", lang)], cancellationToken);

    /// <summary>
    /// What they wrote, the newest first.
    /// </summary>
    /// <param name="first">How many on a page, up to 100. <c>30</c> when left out.</param>
    /// <param name="after">Where to go on from: the <c>next</c> of the page before.</param>
    /// <param name="lang">The language of names and texts. <c>EN</c> when left out.</param>
    /// <remarks>Needs <c>social:read</c>.</remarks>
    public Task<Page<Post>> ViewerPostsAsync(
        int? first = null,
        string? after = null,
        Lang? lang = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<Page<Post>>(Documents.ViewerPosts, [("first", first), ("after", after), ("lang", lang)], cancellationToken);

    /// <summary>Every row of <see cref="ViewerPostsAsync"/>, a page at a time.</summary>
    public async IAsyncEnumerable<Post> ViewerPostsAllAsync(
        int? first = null,
        string? after = null,
        Lang? lang = null,
        [EnumeratorCancellation] CancellationToken cancellationToken = default)
    {
        do
        {
            var page = await ViewerPostsAsync(
                first: first ?? 50,
                after: after,
                lang: lang,
                cancellationToken: cancellationToken).ConfigureAwait(false);
            foreach (var row in page)
            {
                yield return row;
            }
            after = page.Next;
        }
        while (after is not null);
    }

    /// <summary>
    /// What the people they follow wrote, the newest first.
    /// </summary>
    /// <param name="first">How many on a page, up to 100. <c>30</c> when left out.</param>
    /// <param name="after">Where to go on from: the <c>next</c> of the page before.</param>
    /// <param name="lang">The language of names and texts. <c>EN</c> when left out.</param>
    /// <remarks>Needs <c>social:read</c>.</remarks>
    public Task<Page<Post>> ViewerFeedAsync(
        int? first = null,
        string? after = null,
        Lang? lang = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<Page<Post>>(Documents.ViewerFeed, [("first", first), ("after", after), ("lang", lang)], cancellationToken);

    /// <summary>Every row of <see cref="ViewerFeedAsync"/>, a page at a time.</summary>
    public async IAsyncEnumerable<Post> ViewerFeedAllAsync(
        int? first = null,
        string? after = null,
        Lang? lang = null,
        [EnumeratorCancellation] CancellationToken cancellationToken = default)
    {
        do
        {
            var page = await ViewerFeedAsync(
                first: first ?? 50,
                after: after,
                lang: lang,
                cancellationToken: cancellationToken).ConfigureAwait(false);
            foreach (var row in page)
            {
                yield return row;
            }
            after = page.Next;
        }
        while (after is not null);
    }

    /// <summary>
    /// How they voted on a post: 1, -1, or 0.
    /// </summary>
    /// <param name="postId">The post's <c>id</c>.</param>
    /// <remarks>Needs <c>social:read</c>.</remarks>
    public Task<int> ViewerVoteAsync(string postId, CancellationToken cancellationToken = default) =>
        Core.AskAsync<int>(Documents.ViewerVote, [("postId", postId)], cancellationToken);

    /// <summary>
    /// Put an anime under a status, or take it out from under one with <c>null</c>. The
    /// episode and the score stay.
    /// </summary>
    /// <param name="animeId">The anime's <c>id</c>, as an answer gave it.</param>
    /// <param name="status">It has to be written, even when it is <c>null</c>.</param>
    /// <param name="lang">The language of names and texts. <c>EN</c> when left out.</param>
    /// <remarks>Needs <c>lists:write</c>.</remarks>
    public Task<Entry> SetStatusAsync(
        string animeId,
        WatchStatus? status,
        Lang? lang = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<Entry>(Documents.SetStatus, [("animeId", animeId), ("status", status), ("lang", lang)], cancellationToken);

    /// <summary>
    /// Say which episode the person has watched up to. The first episode of an
    /// anime with no status, or a planned one, makes it <c>WATCHING</c>.
    /// </summary>
    /// <param name="animeId">The anime's <c>id</c>, as an answer gave it.</param>
    /// <param name="episode">The last episode watched.</param>
    /// <param name="rewatching">Whether they have seen it before.</param>
    /// <param name="lang">The language of names and texts. <c>EN</c> when left out.</param>
    /// <remarks>Needs <c>lists:write</c>.</remarks>
    public Task<Entry> SetProgressAsync(
        string animeId,
        int episode,
        bool? rewatching = null,
        Lang? lang = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<Entry>(Documents.SetProgress, [("animeId", animeId), ("episode", episode), ("rewatching", rewatching), ("lang", lang)], cancellationToken);

    /// <summary>
    /// Score an anime from 1 to 10, or take the score back with <c>null</c>.
    /// </summary>
    /// <param name="animeId">The anime's <c>id</c>, as an answer gave it.</param>
    /// <param name="score">It has to be written, even when it is <c>null</c>.</param>
    /// <param name="lang">The language of names and texts. <c>EN</c> when left out.</param>
    /// <remarks>Needs <c>lists:write</c>.</remarks>
    public Task<Entry> RateAsync(
        string animeId,
        int? score,
        Lang? lang = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<Entry>(Documents.Rate, [("animeId", animeId), ("score", score), ("lang", lang)], cancellationToken);

    /// <summary>
    /// A list by its <c>code</c>, the last part of its address. One you may not see is
    /// like one that does not exist.
    /// </summary>
    /// <param name="code">The last part of the list's address.</param>
    /// <remarks>Needs <c>lists:read</c> or <c>people:read</c>.</remarks>
    public Task<AnimeList> ListAsync(string code, CancellationToken cancellationToken = default) =>
        Core.AskAsync<AnimeList>(Documents.List, [("code", code)], cancellationToken);

    /// <summary>
    /// What is in a list.
    /// </summary>
    /// <param name="code">The last part of the list's address.</param>
    /// <param name="sort">What comes first. <c>ARRANGED</c> when left out.</param>
    /// <param name="text">Only what has this in any of its names.</param>
    /// <param name="first">How many on a page, up to 100. <c>30</c> when left out.</param>
    /// <param name="after">Where to go on from: the <c>next</c> of the page before.</param>
    /// <param name="lang">The language of names and texts. <c>EN</c> when left out.</param>
    /// <remarks>Needs <c>lists:read</c> or <c>people:read</c>.</remarks>
    public Task<Page<ListItem>> ListItemsAsync(
        string code,
        ListSort? sort = null,
        string? text = null,
        int? first = null,
        string? after = null,
        Lang? lang = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<Page<ListItem>>(Documents.ListItems, [("code", code), ("sort", sort), ("text", text), ("first", first), ("after", after), ("lang", lang)], cancellationToken);

    /// <summary>Every row of <see cref="ListItemsAsync"/>, a page at a time.</summary>
    public async IAsyncEnumerable<ListItem> ListItemsAllAsync(
        string code,
        ListSort? sort = null,
        string? text = null,
        int? first = null,
        string? after = null,
        Lang? lang = null,
        [EnumeratorCancellation] CancellationToken cancellationToken = default)
    {
        do
        {
            var page = await ListItemsAsync(
                code: code,
                sort: sort,
                text: text,
                first: first ?? 50,
                after: after,
                lang: lang,
                cancellationToken: cancellationToken).ConfigureAwait(false);
            foreach (var row in page)
            {
                yield return row;
            }
            after = page.Next;
        }
        while (after is not null);
    }

    /// <summary>
    /// What is said under a list, the newest first.
    /// </summary>
    /// <param name="code">The last part of the list's address.</param>
    /// <param name="first">How many on a page, up to 100. <c>30</c> when left out.</param>
    /// <param name="after">Where to go on from: the <c>next</c> of the page before.</param>
    /// <param name="lang">The language of names and texts. <c>EN</c> when left out.</param>
    /// <remarks>Needs <c>people:read</c>.</remarks>
    public Task<Page<Post>> ListCommentsAsync(
        string code,
        int? first = null,
        string? after = null,
        Lang? lang = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<Page<Post>>(Documents.ListComments, [("code", code), ("first", first), ("after", after), ("lang", lang)], cancellationToken);

    /// <summary>Every row of <see cref="ListCommentsAsync"/>, a page at a time.</summary>
    public async IAsyncEnumerable<Post> ListCommentsAllAsync(
        string code,
        int? first = null,
        string? after = null,
        Lang? lang = null,
        [EnumeratorCancellation] CancellationToken cancellationToken = default)
    {
        do
        {
            var page = await ListCommentsAsync(
                code: code,
                first: first ?? 50,
                after: after,
                lang: lang,
                cancellationToken: cancellationToken).ConfigureAwait(false);
            foreach (var row in page)
            {
                yield return row;
            }
            after = page.Next;
        }
        while (after is not null);
    }

    /// <summary>
    /// Make a list. It is private until it is made public.
    /// </summary>
    /// <param name="name">Without one it is shown as its status.</param>
    /// <param name="status">The status everything in it will have. Leave it out for a list of your own kind.</param>
    /// <param name="color"><c>#RRGGBB</c>. Without one it gets the colour of its status.</param>
    /// <remarks>Needs <c>lists:write</c>.</remarks>
    public Task<AnimeList> CreateListAsync(
        string? name = null,
        WatchStatus? status = null,
        string? color = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<AnimeList>(Documents.CreateList, [("name", name), ("status", status), ("color", color)], cancellationToken);

    /// <summary>
    /// Change what a list is called, says and looks like, and who sees it. What is
    /// left out stays.
    /// </summary>
    /// <param name="id">The thing's <c>id</c>, as an answer gave it.</param>
    /// <param name="name">An empty text takes the name off.</param>
    /// <param name="about">What it says about itself.</param>
    /// <param name="color"><c>#RRGGBB</c>.</param>
    /// <param name="public">Whether everybody may see it.</param>
    /// <remarks>Needs <c>lists:write</c>.</remarks>
    public Task<AnimeList> UpdateListAsync(
        string id,
        string? name = null,
        string? about = null,
        string? color = null,
        bool? @public = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<AnimeList>(Documents.UpdateList, [("id", id), ("name", name), ("about", about), ("color", color), ("public", @public)], cancellationToken);

    /// <summary>
    /// Delete a list with everything in it. Answers with its <c>id</c>.
    /// </summary>
    /// <param name="id">The thing's <c>id</c>, as an answer gave it.</param>
    /// <remarks>Needs <c>lists:write</c>.</remarks>
    public Task<string> DeleteListAsync(string id, CancellationToken cancellationToken = default) =>
        Core.AskAsync<string>(Documents.DeleteList, [("id", id)], cancellationToken);

    /// <summary>
    /// Put an anime in a list. When it is there already, only the note changes. An
    /// anime has one status, so putting it in a status list takes it out of the
    /// others.
    /// </summary>
    /// <param name="listId">The list's <c>id</c>, not the <c>code</c> in its address.</param>
    /// <param name="animeId">The anime's <c>id</c>, as an answer gave it.</param>
    /// <param name="note">A word about why it is there.</param>
    /// <remarks>Needs <c>lists:write</c>.</remarks>
    public Task<AnimeList> AddToListAsync(
        string listId,
        string animeId,
        string? note = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<AnimeList>(Documents.AddToList, [("listId", listId), ("animeId", animeId), ("note", note)], cancellationToken);

    /// <summary>
    /// Take an anime out of a list. One that is not there is not an error.
    /// </summary>
    /// <param name="listId">The list's <c>id</c>, not the <c>code</c> in its address.</param>
    /// <param name="animeId">The anime's <c>id</c>, as an answer gave it.</param>
    /// <remarks>Needs <c>lists:write</c>.</remarks>
    public Task<AnimeList> RemoveFromListAsync(
        string listId,
        string animeId,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<AnimeList>(Documents.RemoveFromList, [("listId", listId), ("animeId", animeId)], cancellationToken);

    /// <summary>
    /// Keep somebody's list among the person's saved ones.
    /// </summary>
    /// <param name="listId">The list's <c>id</c>, not the <c>code</c> in its address.</param>
    /// <remarks>Needs <c>lists:write</c>.</remarks>
    public Task<AnimeList> SaveListAsync(string listId, CancellationToken cancellationToken = default) =>
        Core.AskAsync<AnimeList>(Documents.SaveList, [("listId", listId)], cancellationToken);

    /// <summary>
    /// Take a list out of the saved ones. One that is not there is not an error.
    /// </summary>
    /// <param name="listId">The list's <c>id</c>, not the <c>code</c> in its address.</param>
    /// <remarks>Needs <c>lists:write</c>.</remarks>
    public Task<AnimeList> UnsaveListAsync(string listId, CancellationToken cancellationToken = default) =>
        Core.AskAsync<AnimeList>(Documents.UnsaveList, [("listId", listId)], cancellationToken);

    /// <summary>
    /// Say something under a list, or about one anime in it. The owner may have
    /// closed it to answers.
    /// </summary>
    /// <param name="listId">The list's <c>id</c>, not the <c>code</c> in its address.</param>
    /// <param name="text">What to say.</param>
    /// <param name="animeId">The anime's <c>id</c>, as an answer gave it.</param>
    /// <param name="lang">The language of names and texts. <c>EN</c> when left out.</param>
    /// <remarks>Needs <c>social:write</c>.</remarks>
    public Task<Post> CommentOnListAsync(
        string listId,
        string text,
        string? animeId = null,
        Lang? lang = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<Post>(Documents.CommentOnList, [("listId", listId), ("text", text), ("animeId", animeId), ("lang", lang)], cancellationToken);

    /// <summary>
    /// Somebody's profile, by any name they go by.
    /// </summary>
    /// <param name="nickname">Any name they go by.</param>
    /// <param name="lang">The language of names and texts. <c>EN</c> when left out.</param>
    /// <remarks>Needs <c>people:read</c>.</remarks>
    public Task<User> UserAsync(string nickname, Lang? lang = null, CancellationToken cancellationToken = default) =>
        Core.AskAsync<User>(Documents.User, [("nickname", nickname), ("lang", lang)], cancellationToken);

    /// <summary>
    /// People with an account whose name has this text in it.
    /// </summary>
    /// <param name="text">What to look for.</param>
    /// <param name="first">How many on a page, up to 100. <c>4</c> when left out.</param>
    /// <remarks>Needs <c>catalog:read</c> and <c>people:read</c>.</remarks>
    public Task<IReadOnlyList<UserCard>> SearchUsersAsync(
        string text,
        int? first = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<IReadOnlyList<UserCard>>(Documents.SearchUsers, [("text", text), ("first", first)], cancellationToken);

    /// <summary>
    /// Somebody's lists in numbers. Nothing when they keep them to themselves.
    /// </summary>
    /// <param name="nickname">Any name they go by.</param>
    /// <remarks>Needs <c>people:read</c>.</remarks>
    public Task<ListStats?> UserStatsAsync(string nickname, CancellationToken cancellationToken = default) =>
        Core.AskAsync<ListStats?>(Documents.UserStats, [("nickname", nickname)], cancellationToken);

    /// <summary>
    /// Somebody's lists that you may see, in the order they keep them.
    /// </summary>
    /// <param name="nickname">Any name they go by.</param>
    /// <param name="first">How many on a page, up to 100. <c>30</c> when left out.</param>
    /// <param name="after">Where to go on from: the <c>next</c> of the page before.</param>
    /// <remarks>Needs <c>people:read</c>.</remarks>
    public Task<Page<AnimeListCard>> UserListsAsync(
        string nickname,
        int? first = null,
        string? after = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<Page<AnimeListCard>>(Documents.UserLists, [("nickname", nickname), ("first", first), ("after", after)], cancellationToken);

    /// <summary>Every row of <see cref="UserListsAsync"/>, a page at a time.</summary>
    public async IAsyncEnumerable<AnimeListCard> UserListsAllAsync(
        string nickname,
        int? first = null,
        string? after = null,
        [EnumeratorCancellation] CancellationToken cancellationToken = default)
    {
        do
        {
            var page = await UserListsAsync(
                nickname: nickname,
                first: first ?? 50,
                after: after,
                cancellationToken: cancellationToken).ConfigureAwait(false);
            foreach (var row in page)
            {
                yield return row;
            }
            after = page.Next;
        }
        while (after is not null);
    }

    /// <summary>
    /// Who follows somebody, the newest first. Refused when they hide it.
    /// </summary>
    /// <param name="nickname">Any name they go by.</param>
    /// <param name="first">How many on a page, up to 100. <c>30</c> when left out.</param>
    /// <param name="after">Where to go on from: the <c>next</c> of the page before.</param>
    /// <remarks>Needs <c>people:read</c>.</remarks>
    public Task<Page<UserCard>> UserFollowersAsync(
        string nickname,
        int? first = null,
        string? after = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<Page<UserCard>>(Documents.UserFollowers, [("nickname", nickname), ("first", first), ("after", after)], cancellationToken);

    /// <summary>Every row of <see cref="UserFollowersAsync"/>, a page at a time.</summary>
    public async IAsyncEnumerable<UserCard> UserFollowersAllAsync(
        string nickname,
        int? first = null,
        string? after = null,
        [EnumeratorCancellation] CancellationToken cancellationToken = default)
    {
        do
        {
            var page = await UserFollowersAsync(
                nickname: nickname,
                first: first ?? 50,
                after: after,
                cancellationToken: cancellationToken).ConfigureAwait(false);
            foreach (var row in page)
            {
                yield return row;
            }
            after = page.Next;
        }
        while (after is not null);
    }

    /// <summary>
    /// Whom somebody follows, the newest first. Refused when they hide it.
    /// </summary>
    /// <param name="nickname">Any name they go by.</param>
    /// <param name="first">How many on a page, up to 100. <c>30</c> when left out.</param>
    /// <param name="after">Where to go on from: the <c>next</c> of the page before.</param>
    /// <remarks>Needs <c>people:read</c>.</remarks>
    public Task<Page<UserCard>> UserFollowingAsync(
        string nickname,
        int? first = null,
        string? after = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<Page<UserCard>>(Documents.UserFollowing, [("nickname", nickname), ("first", first), ("after", after)], cancellationToken);

    /// <summary>Every row of <see cref="UserFollowingAsync"/>, a page at a time.</summary>
    public async IAsyncEnumerable<UserCard> UserFollowingAllAsync(
        string nickname,
        int? first = null,
        string? after = null,
        [EnumeratorCancellation] CancellationToken cancellationToken = default)
    {
        do
        {
            var page = await UserFollowingAsync(
                nickname: nickname,
                first: first ?? 50,
                after: after,
                cancellationToken: cancellationToken).ConfigureAwait(false);
            foreach (var row in page)
            {
                yield return row;
            }
            after = page.Next;
        }
        while (after is not null);
    }

    /// <summary>
    /// What people wrote, the newest first: everybody, one person, or about one
    /// anime. Give at most one of the two. Answers are in <c>replies</c>.
    /// </summary>
    /// <param name="author">By any name they go by.</param>
    /// <param name="animeId">The anime's <c>id</c>, as an answer gave it.</param>
    /// <param name="first">How many on a page, up to 100. <c>30</c> when left out.</param>
    /// <param name="after">Where to go on from: the <c>next</c> of the page before.</param>
    /// <param name="lang">The language of names and texts. <c>EN</c> when left out.</param>
    /// <remarks>Needs <c>people:read</c> or <c>social:read</c>.</remarks>
    public Task<Page<Post>> PostsAsync(
        string? author = null,
        string? animeId = null,
        int? first = null,
        string? after = null,
        Lang? lang = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<Page<Post>>(Documents.Posts, [("author", author), ("animeId", animeId), ("first", first), ("after", after), ("lang", lang)], cancellationToken);

    /// <summary>Every row of <see cref="PostsAsync"/>, a page at a time.</summary>
    public async IAsyncEnumerable<Post> PostsAllAsync(
        string? author = null,
        string? animeId = null,
        int? first = null,
        string? after = null,
        Lang? lang = null,
        [EnumeratorCancellation] CancellationToken cancellationToken = default)
    {
        do
        {
            var page = await PostsAsync(
                author: author,
                animeId: animeId,
                first: first ?? 50,
                after: after,
                lang: lang,
                cancellationToken: cancellationToken).ConfigureAwait(false);
            foreach (var row in page)
            {
                yield return row;
            }
            after = page.Next;
        }
        while (after is not null);
    }

    /// <summary>
    /// One post. One that is gone, or that you may not see, is like one that never
    /// was.
    /// </summary>
    /// <param name="id">The thing's <c>id</c>, as an answer gave it.</param>
    /// <param name="lang">The language of names and texts. <c>EN</c> when left out.</param>
    /// <remarks>Needs <c>people:read</c> or <c>social:read</c>.</remarks>
    public Task<Post> PostAsync(string id, Lang? lang = null, CancellationToken cancellationToken = default) =>
        Core.AskAsync<Post>(Documents.Post, [("id", id), ("lang", lang)], cancellationToken);

    /// <summary>
    /// The answers under a post, the newest first.
    /// </summary>
    /// <param name="postId">The post's <c>id</c>.</param>
    /// <param name="first">How many on a page, up to 100. <c>30</c> when left out.</param>
    /// <param name="after">Where to go on from: the <c>next</c> of the page before.</param>
    /// <param name="lang">The language of names and texts. <c>EN</c> when left out.</param>
    /// <remarks>Needs <c>people:read</c> or <c>social:read</c>.</remarks>
    public Task<Page<Post>> RepliesAsync(
        string postId,
        int? first = null,
        string? after = null,
        Lang? lang = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<Page<Post>>(Documents.Replies, [("postId", postId), ("first", first), ("after", after), ("lang", lang)], cancellationToken);

    /// <summary>Every row of <see cref="RepliesAsync"/>, a page at a time.</summary>
    public async IAsyncEnumerable<Post> RepliesAllAsync(
        string postId,
        int? first = null,
        string? after = null,
        Lang? lang = null,
        [EnumeratorCancellation] CancellationToken cancellationToken = default)
    {
        do
        {
            var page = await RepliesAsync(
                postId: postId,
                first: first ?? 50,
                after: after,
                lang: lang,
                cancellationToken: cancellationToken).ConfigureAwait(false);
            foreach (var row in page)
            {
                yield return row;
            }
            after = page.Next;
        }
        while (after is not null);
    }

    /// <summary>
    /// Posts that have this text in them, the newest first.
    /// </summary>
    /// <param name="text">What to look for.</param>
    /// <param name="first">How many on a page, up to 100. <c>3</c> when left out.</param>
    /// <param name="lang">The language of names and texts. <c>EN</c> when left out.</param>
    /// <remarks>Needs <c>catalog:read</c> and <c>people:read</c> or <c>catalog:read</c> and <c>social:read</c>.</remarks>
    public Task<IReadOnlyList<Post>> SearchPostsAsync(
        string text,
        int? first = null,
        Lang? lang = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<IReadOnlyList<Post>>(Documents.SearchPosts, [("text", text), ("first", first), ("lang", lang)], cancellationToken);

    /// <summary>
    /// Write a post: on the person's timeline, about an anime, or under another
    /// post.
    /// </summary>
    /// <param name="text">What to look for.</param>
    /// <param name="animeId">The anime it is about.</param>
    /// <param name="episode">The episode it is about.</param>
    /// <param name="replyTo">The post it answers.</param>
    /// <param name="lang">The language of names and texts. <c>EN</c> when left out.</param>
    /// <remarks>Needs <c>social:write</c>.</remarks>
    public Task<Post> CreatePostAsync(
        string text,
        string? animeId = null,
        int? episode = null,
        string? replyTo = null,
        Lang? lang = null,
        CancellationToken cancellationToken = default) =>
        Core.AskAsync<Post>(Documents.CreatePost, [("text", text), ("animeId", animeId), ("episode", episode), ("replyTo", replyTo), ("lang", lang)], cancellationToken);

    /// <summary>
    /// Delete a post of the person's own. Answers with its <c>id</c>.
    /// </summary>
    /// <param name="id">The thing's <c>id</c>, as an answer gave it.</param>
    /// <remarks>Needs <c>social:write</c>.</remarks>
    public Task<string> DeletePostAsync(string id, CancellationToken cancellationToken = default) =>
        Core.AskAsync<string>(Documents.DeletePost, [("id", id)], cancellationToken);

    /// <summary>
    /// Vote on a post: 1 is up, -1 is down, 0 takes the vote back. Answers with the
    /// vote.
    /// </summary>
    /// <param name="postId">The post's <c>id</c>.</param>
    /// <param name="value">1, -1 or 0.</param>
    /// <remarks>Needs <c>social:write</c>.</remarks>
    public Task<int> VoteAsync(string postId, int value, CancellationToken cancellationToken = default) =>
        Core.AskAsync<int>(Documents.Vote, [("postId", postId), ("value", value)], cancellationToken);

    /// <summary>
    /// Follow somebody. Following them already is not an error.
    /// </summary>
    /// <param name="userId">The person's <c>id</c>, not their nickname.</param>
    /// <remarks>Needs <c>social:write</c>.</remarks>
    public Task<UserCard> FollowAsync(string userId, CancellationToken cancellationToken = default) =>
        Core.AskAsync<UserCard>(Documents.Follow, [("userId", userId)], cancellationToken);

    /// <summary>
    /// Stop following somebody. Not following them is not an error.
    /// </summary>
    /// <param name="userId">The person's <c>id</c>, not their nickname.</param>
    /// <remarks>Needs <c>social:write</c>.</remarks>
    public Task<UserCard> UnfollowAsync(string userId, CancellationToken cancellationToken = default) =>
        Core.AskAsync<UserCard>(Documents.Unfollow, [("userId", userId)], cancellationToken);
}
