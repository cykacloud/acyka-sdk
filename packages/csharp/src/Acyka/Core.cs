using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;

namespace Acyka;

public sealed record Options
{
    /// <summary>Where to ask; nobody but us needs to change this.</summary>
    public string Url { get; init; } = "https://public-api.acyka.dev/graphql";

    /// <summary>For the client's own <c>HttpClient</c>; one of yours keeps its own.</summary>
    public TimeSpan Timeout { get; init; } = TimeSpan.FromSeconds(30);

    /// <summary>How many times a retryable answer is retried; 0 turns it off entirely.</summary>
    public int Retries { get; init; } = 3;

    /// <summary>
    /// The longest this will ever wait on a 429 before giving up.
    ///
    /// Without a ceiling, a client that has spent its minute and asked for a
    /// hundred pages awaits the whole window inside one call — which looks
    /// exactly like a hang to whoever is waiting on it.
    /// </summary>
    public TimeSpan MaxWait { get; init; } = TimeSpan.FromSeconds(65);

    /// <summary>Told after every answer, so a caller can watch its own budget.</summary>
    public Action<Pace>? OnPace { get; init; }

    public string UserAgent { get; init; } = "acyka-csharp/1";
}

/// <summary>One of the documents this client sends, and how to read its answer.</summary>
internal sealed record Question
{
    /// <summary>The operation's name, which is what an exception says was asked.</summary>
    public required string Name { get; init; }

    public required string Text { get; init; }

    /// <summary>The way down from <c>data</c> to the answer.</summary>
    public string[] At { get; init; } = [];

    /// <summary>No answer is an answer: a null is handed over rather than thrown.</summary>
    public bool Maybe { get; init; }

    /// <summary>The variables whose null means something, and is sent.</summary>
    public IReadOnlyCollection<string> Written { get; init; } = [];

    /// <summary>It changes something, so it is not sent again unless it was turned away.</summary>
    public bool Change { get; init; }
}

/// <summary>
/// One question, and everything that happens around it.
///
/// The generated methods are thin on purpose — they name a document and its
/// variables, and hand all of the interesting decisions here: waiting exactly as
/// long as the server asked, retrying only what is safe to retry, refreshing once
/// on a 401, taking the answer out of its wrapping, and turning a refusal into
/// the right exception, by the word it carries.
///
/// A change is not sent twice when nobody can say whether the first one
/// happened: that is how a post gets written twice.
/// </summary>
public sealed class Core
{
    private readonly IAuth _auth;
    private readonly Options _options;
    private readonly HttpClient _http;

    internal Core(IAuth auth, Options options, HttpClient? http)
    {
        _auth = auth;
        _options = options;
        // Somebody else's client is left as it is: it may be shared, and one that has
        // sent anything refuses to have its timeout changed.
        _http = http ?? new HttpClient { Timeout = options.Timeout };
    }

    /// <summary>What the last answer said about this client's minute.</summary>
    public Pace Pace { get; private set; }

    internal async Task<T> AskAsync<T>(Question question, (string, object?)[] variables, CancellationToken cancellationToken)
    {
        var answer = await AnswerAsync(question, variables, cancellationToken).ConfigureAwait(false);
        try
        {
            return answer.ValueKind == JsonValueKind.Null ? default! : answer.Deserialize<T>()!;
        }
        catch (JsonException cause)
        {
            throw new MalformedException(question.Name, cause);
        }
    }

    private async Task<JsonElement> AnswerAsync(
        Question question,
        (string, object?)[] variables,
        CancellationToken cancellationToken)
    {
        // What is null was not given and is left out, so the server uses its own
        // default, unless its null means something; `0` and `false` are answers.
        var given = new JsonObject();
        foreach (var (name, value) in variables)
        {
            if (value is not null || question.Written.Contains(name))
            {
                given[name] = value is null ? null : JsonSerializer.SerializeToNode(value);
            }
        }
        var body = new JsonObject { ["query"] = question.Text, ["variables"] = given }.ToJsonString();

        // a change that may have happened already may not happen twice
        var again = !question.Change;
        var refreshed = false;
        var attempt = 0;

        while (true)
        {
            using var request = new HttpRequestMessage(HttpMethod.Post, _options.Url);
            var token = await _auth.FreshAsync(cancellationToken).ConfigureAwait(false);
            if (token.Length > 0)
            {
                request.Headers.TryAddWithoutValidation("Authorization", $"Bearer {token}");
            }
            request.Headers.TryAddWithoutValidation("Accept", "application/json");
            request.Headers.TryAddWithoutValidation("User-Agent", _options.UserAgent);
            request.Content = new StringContent(body, Encoding.UTF8, "application/json");

            HttpResponseMessage response;
            try
            {
                response = await _http.SendAsync(request, cancellationToken).ConfigureAwait(false);
            }
            catch (Exception cause) when (cause is HttpRequestException or TaskCanceledException
                && !cancellationToken.IsCancellationRequested)
            {
                // Nothing answered. Worth one more go for the same reason a 5xx
                // is — a dropped socket during a deploy is a gap, not a refusal.
                if (again && attempt < _options.Retries)
                {
                    await Task.Delay(Backoff(attempt), cancellationToken).ConfigureAwait(false);
                    attempt += 1;
                    continue;
                }
                throw new UnreachableException(question.Name, cause);
            }

            using (response)
            {
                var pace = new Pace(
                    Number(response, "X-RateLimit-Limit"),
                    Number(response, "X-RateLimit-Remaining"),
                    Number(response, "X-RateLimit-Reset"),
                    Number(response, "X-Query-Cost"));
                Pace = pace;
                _options.OnPace?.Invoke(pace);

                var said = await response.Content.ReadAsStringAsync(cancellationToken).ConfigureAwait(false);
                var answered = Parsed(said);
                var wrong = Wrong(answered);
                if (response.IsSuccessStatusCode && wrong is null && answered.ValueKind == JsonValueKind.Object)
                {
                    return Unwrap(question, answered.TryGetProperty("data", out var data) ? data : default);
                }

                var overTheWire = (int)response.StatusCode;
                var (message, detail) = wrong ?? (string.Empty, default);
                message = message.Length > 0 ? message : $"The API answered with HTTP {overTheWire}.";
                var status = Refusals.StatusOf(detail, overTheWire);

                if (status == 401 && !refreshed)
                {
                    refreshed = true;
                    _auth.Forget();
                    var next = string.Empty;
                    try
                    {
                        next = await _auth.FreshAsync(cancellationToken).ConfigureAwait(false);
                    }
                    catch (Exception)
                    {
                        // Nothing to try again with, which is what the line below says.
                    }
                    if (next.Length > 0) continue;
                    // A second 401 after this is the server saying the
                    // credential is wrong rather than stale.
                    throw new UnauthenticatedException(message, detail, question.Name);
                }

                var asked = Number(response, "Retry-After") ?? Whole(detail, "retryAfter") ?? pace.Reset ?? 0;
                if ((status == 429 || (again && status >= 500)) && attempt < _options.Retries)
                {
                    var wait = status == 429
                        // The server's own number rather than a guess: too little
                        // and it is refused again, too much and the client waits
                        // for nothing.
                        ? TimeSpan.FromSeconds(Math.Max(asked, 1))
                        : Backoff(attempt);

                    if (wait <= _options.MaxWait)
                    {
                        await Task.Delay(wait, cancellationToken).ConfigureAwait(false);
                        attempt += 1;
                        continue;
                    }
                }

                throw Refusals.Of(status, message, detail, question.Name, (int)asked);
            }
        }
    }

    private static readonly JsonElement Nothing = JsonSerializer.SerializeToElement<object?>(null);

    /// <summary>The answer, out of the wrapping it came in.</summary>
    private static JsonElement Unwrap(Question question, JsonElement data)
    {
        var here = data;
        for (var depth = 0; depth < question.At.Length; depth += 1)
        {
            here = here.ValueKind == JsonValueKind.Object && here.TryGetProperty(question.At[depth], out var next) ? next : default;
            if (here.ValueKind is not (JsonValueKind.Null or JsonValueKind.Undefined))
            {
                continue;
            }
            if (question.Maybe)
            {
                return Nothing;
            }
            if (depth == 0)
            {
                throw new NotFoundException(
                    "There is nothing by that name, or it is not for you to see.",
                    JsonSerializer.SerializeToElement(new { code = "NOT_FOUND" }),
                    question.Name);
            }
            // further in: something that is there and is not shown to whoever is asking
            var field = string.Join('.', question.At[..(depth + 1)]);
            throw new NotAllowedException(
                "They keep this to themselves.",
                JsonSerializer.SerializeToElement(new { code = "NOT_ALLOWED", field }),
                question.Name);
        }
        return here;
    }

    /// <summary>What a body says went wrong, or nothing if nothing did.</summary>
    private static (string Message, JsonElement Detail)? Wrong(JsonElement body)
    {
        if (body.ValueKind != JsonValueKind.Object
            || !body.TryGetProperty("errors", out var errors)
            || errors.ValueKind != JsonValueKind.Array
            || errors.GetArrayLength() == 0)
        {
            return null;
        }
        var first = errors[0];
        return (Text(first, "message") ?? string.Empty, first.TryGetProperty("extensions", out var more) ? more : default);
    }

    /// <summary>
    /// A body, or nothing: a proxy's own 502 is html, and a parse error there
    /// would tell the caller nothing about what happened.
    /// </summary>
    private static JsonElement Parsed(string said)
    {
        try
        {
            using var parsed = JsonDocument.Parse(said);
            return parsed.RootElement.Clone();
        }
        catch (JsonException)
        {
            return default;
        }
    }

    internal static string? Text(JsonElement of, string name) =>
        of.ValueKind == JsonValueKind.Object && of.TryGetProperty(name, out var value) && value.ValueKind == JsonValueKind.String
            ? value.GetString()
            : null;

    private static long? Whole(JsonElement of, string name) =>
        of.ValueKind == JsonValueKind.Object
        && of.TryGetProperty(name, out var value)
        && value.ValueKind == JsonValueKind.Number
        && value.TryGetInt64(out var number)
            ? number
            : null;

    private static long? Number(HttpResponseMessage response, string name) =>
        response.Headers.TryGetValues(name, out var values)
        && long.TryParse(values.FirstOrDefault(), out var parsed)
            ? parsed
            : null;

    private static TimeSpan Backoff(int attempt) =>
        TimeSpan.FromMilliseconds(Math.Min(250 * Math.Pow(2, Math.Min(attempt, 4)), 4000));
}
