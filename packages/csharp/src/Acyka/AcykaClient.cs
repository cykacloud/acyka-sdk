using System.Text.Json;

namespace Acyka;

/// <summary>
/// The <see href="https://acyka.cc">Acyka</see> API for .NET: the anime catalogue,
/// public profiles, and the lists and posts of whoever signed in to your application.
///
/// <code>
/// // your application by itself: the catalogue and public profiles
/// var acyka = new AcykaClient(clientId, clientSecret);
/// var anime = await acyka.AnimeAsync(shikimoriId: 52991);
///
/// await foreach (var found in acyka.CatalogAllAsync(genres: ["Drama"], minScore: 8))
///     Console.WriteLine(found.Name);
///
/// // a person who signed in, with a token that renews itself
/// var theirs = new AcykaClient(clientId, tokens, clientSecret, keep: Save);
/// await theirs.SetStatusAsync(anime.Id, "WATCHING");
/// </code>
///
/// The methods are generated from the public schema and called what it calls them;
/// <see cref="AskAsync"/> sends a question of your own. The rest is written by hand:
/// the token that renews itself, the waiting the server asks for, the walk through the
/// pages, one exception to a refusal, and the check of a webhook.
///
/// Documentation: <see href="https://acyka.dev"/>
/// </summary>
public sealed partial class AcykaClient
{
    /// <summary>
    /// Nobody in particular: the catalogue and public profiles with no application and no
    /// token, 60 questions a minute from one address.
    /// </summary>
    public AcykaClient(Options? options = null, HttpClient? http = null)
        : this(new Anonymous(), options, http) { }

    /// <summary>
    /// Your application by itself, for a bot, a script, anything with no person in it.
    ///
    /// It can hold <c>catalog:read</c> and <c>people:read</c>, and asks for both unless
    /// <paramref name="scopes"/> says otherwise; the rest is about somebody.
    /// </summary>
    public AcykaClient(
        string clientId,
        string clientSecret,
        IReadOnlyList<string>? scopes = null,
        Options? options = null,
        Endpoints? endpoints = null,
        HttpClient? http = null)
        : this(new AppOnly(clientId, clientSecret, scopes, endpoints, http), options, http) { }

    /// <summary>
    /// A person who signed in. The token is renewed when it runs out, and
    /// <paramref name="keep"/> is told: store what it is handed, because the refresh
    /// token changes each time and an old one signs the person out.
    /// </summary>
    public AcykaClient(
        string clientId,
        Tokens tokens,
        string? clientSecret = null,
        Keeper? keep = null,
        Options? options = null,
        Endpoints? endpoints = null,
        HttpClient? http = null)
        : this(new UserToken(clientId, tokens, clientSecret, keep, endpoints, http), options, http) { }

    /// <summary>A token you got some other way. When it runs out, it has run out.</summary>
    public AcykaClient(string token, Options? options = null, HttpClient? http = null)
        : this(new BearerToken(token), options, http) { }

    /// <summary>Your own way to hold a token.</summary>
    public AcykaClient(IAuth auth, Options? options = null, HttpClient? http = null)
    {
        Auth = auth;
        Core = new Core(auth, options ?? new Options(), http);
    }

    public IAuth Auth { get; }

    /// <summary>The transport underneath.</summary>
    public Core Core { get; }

    /// <summary>What the last answer said about this client's minute.</summary>
    public Pace Pace => Core.Pace;

    /// <summary>
    /// A question of your own: any GraphQL the schema allows, answered with its whole
    /// <c>data</c>. An answer with an error in it is thrown, not returned.
    /// </summary>
    public Task<JsonElement> AskAsync(
        string text,
        IReadOnlyDictionary<string, object?>? variables = null,
        CancellationToken cancellationToken = default)
    {
        var given = (variables ?? new Dictionary<string, object?>()).Select(one => (one.Key, one.Value)).ToArray();
        var question = new Question
        {
            Name = "ask",
            Text = text,
            // anything that mentions a mutation is taken for one, and not sent twice
            Change = text.Contains("mutation", StringComparison.Ordinal),
            // and a null in a question of your own is a null you wrote
            Written = given.Select(one => one.Key).ToArray(),
        };
        return Core.AskAsync<JsonElement>(question, given, cancellationToken);
    }
}
