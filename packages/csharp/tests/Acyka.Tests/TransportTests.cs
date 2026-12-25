using System.Net;
using System.Text;
using System.Text.Json;
using Acyka;
using Xunit;

namespace Acyka.Tests;

/// <summary>
/// The half of the client a document cannot generate, against a scripted
/// handler rather than a mocked client: what is being tested is what happens to
/// headers, statuses and a body on the way through.
/// </summary>
public class TransportTests
{
    /// <summary>A handler that answers a list and remembers what it was asked.</summary>
    private sealed class Scripted(Queue<HttpResponseMessage> answers) : HttpMessageHandler
    {
        public List<HttpRequestMessage> Asked { get; } = [];

        public List<string> Bodies { get; } = [];

        protected override async Task<HttpResponseMessage> SendAsync(
            HttpRequestMessage request,
            CancellationToken cancellationToken)
        {
            Asked.Add(request);
            Bodies.Add(request.Content is null
                ? string.Empty
                : await request.Content.ReadAsStringAsync(cancellationToken));
            return answers.Count > 0
                ? answers.Dequeue()
                : throw new InvalidOperationException("the script ran out of answers");
        }
    }

    private static HttpResponseMessage Said(int status, string body, params (string, string)[] headers)
    {
        var response = new HttpResponseMessage((HttpStatusCode)status)
        {
            Content = new StringContent(body, Encoding.UTF8, "application/json"),
        };
        foreach (var (name, value) in headers)
        {
            response.Headers.TryAddWithoutValidation(name, value);
        }
        return response;
    }

    private static (AcykaClient, Scripted) Client(
        IEnumerable<HttpResponseMessage> answers,
        Options? options = null,
        IAuth? auth = null)
    {
        var handler = new Scripted(new Queue<HttpResponseMessage>(answers));
        var http = new HttpClient(handler);
        return (
            new AcykaClient(auth ?? new BearerToken("acya_test"), options, http),
            handler);
    }

    private static HttpResponseMessage Ok(string data, params (string, string)[] headers) =>
        Said(200, $$"""{"data":{{data}} }""", headers);

    /// <summary>What the API says when it will not, with the status it goes out under.</summary>
    private static HttpResponseMessage No(int status, string code, string more = "", params (string, string)[] headers) =>
        Said(
            status,
            $$$"""{"errors":[{"message":"A sentence.","extensions":{"code":"{{{code}}}","docs":"https://acyka.dev/{{{code}}}"{{{more}}} } }]}""",
            headers);

    private static string Catalog(IEnumerable<int> ids, string? next = null)
    {
        var rows = ids.Select(id =>
            $$"""
            {"id":"{{id}}","shikimoriId":52991,"url":"https://acyka.cc/anime/52991","name":"Frieren","originalName":null,
             "poster":null,"kind":"TV","adult":false,"status":"RELEASED","year":2023,"episodes":28,
             "score":{"value":9.1,"acyka":null,"votes":0,"outside":9.1} }
            """);
        return $$$"""{"catalog":{"nodes":[{{{string.Join(',', rows)}}}],"next":{{{JsonSerializer.Serialize(next)}}} } }""";
    }

    private static string Variables(string body) => JsonDocument.Parse(body).RootElement.GetProperty("variables").GetRawText();

    [Fact]
    public async Task With_no_keys_it_goes_without_a_token_and_a_refusal_is_not_asked_about_twice()
    {
        var (acyka, handler) = Client([Ok("""{"genres":["Drama"]}"""), No(401, "UNAUTHENTICATED")], auth: new Anonymous());
        Assert.Equal(["Drama"], await acyka.GenresAsync());
        Assert.False(handler.Asked[0].Headers.Contains("Authorization"));
        await Assert.ThrowsAsync<UnauthenticatedException>(() => acyka.ViewerAsync());
        Assert.Equal(2, handler.Asked.Count);
    }

    [Fact]
    public async Task A_question_sends_the_token_and_parses_the_shape()
    {
        var (acyka, handler) = Client([Ok(Catalog([1]))]);
        var found = await acyka.CatalogAsync(text: "frieren");

        Assert.Equal("Frieren", found.Nodes[0].Name);
        Assert.Equal(9.1, found.Nodes[0].Score.Value);
        // Null and zero are different answers, and a client must not collapse them.
        Assert.Null(found.Nodes[0].Score.Acyka);
        Assert.Null(found.Next);

        Assert.Equal(HttpMethod.Post, handler.Asked[0].Method);
        Assert.Equal("https://public-api.acyka.dev/graphql", handler.Asked[0].RequestUri!.ToString());
        Assert.Equal("Bearer acya_test", handler.Asked[0].Headers.Authorization!.ToString());
    }

    [Fact]
    public async Task What_was_not_given_is_not_sent()
    {
        var (acyka, handler) = Client([Ok(Catalog([]))]);
        await acyka.CatalogAsync(genres: ["Drama"], yearFrom: 2020, first: 0);
        // `0` is an answer and is sent; `lang`, never given, is absent, and the
        // server uses its own default.
        Assert.Equal("""{"genres":["Drama"],"yearFrom":2020,"first":0}""", Variables(handler.Bodies[0]));
    }

    [Fact]
    public async Task A_null_that_means_something_is_sent()
    {
        var (acyka, handler) = Client([Ok("""{"rate":null}"""), Ok("""{"setStatus":null}""")]);
        await Assert.ThrowsAsync<NotFoundException>(() => acyka.RateAsync("a1", null));
        await Assert.ThrowsAsync<NotFoundException>(() => acyka.SetStatusAsync("a1", null));
        Assert.Equal(
            ["""{"animeId":"a1","score":null}""", """{"animeId":"a1","status":null}"""],
            handler.Bodies.Select(Variables));
    }

    [Fact]
    public async Task Nothing_is_an_answer_only_where_it_may_be()
    {
        var (acyka, _) = Client([Ok("""{"viewer":{"anime":null}}""")]);
        Assert.Null(await acyka.ViewerEntryAsync("a1"));
    }

    [Theory]
    [InlineData("UNAUTHENTICATED", typeof(UnauthenticatedException))]
    [InlineData("NOT_ALLOWED", typeof(NotAllowedException))]
    [InlineData("NOT_FOUND", typeof(NotFoundException))]
    [InlineData("INVALID", typeof(InvalidException))]
    [InlineData("RATE_LIMITED", typeof(RateLimitedException))]
    public async Task A_refusal_inside_an_answer_is_a_refusal(string code, Type type)
    {
        // over the wire it is a 200: the question was fine, the change was not
        var why = $$$"""
            {"data":{"createPost":null},"errors":[{"message":"Because.","path":["createPost"],
             "extensions":{"code":"{{{code}}}","field":"text","retryAfter":12} }]}
            """;
        // twice, because a 401 is worth one more go
        var (acyka, _) = Client([Said(200, why), Said(200, why)], new Options { Retries = 0 });

        var refused = (AcykaException)await Assert.ThrowsAsync(type, () => acyka.CreatePostAsync("hello"));
        Assert.Equal(("Because.", code, "text"), (refused.Message, refused.Code, refused.Field("field")));
        Assert.Equal(12, (refused as RateLimitedException)?.RetryAfter ?? 12);
    }

    [Fact]
    public async Task An_entry_in_errors_under_a_200_is_a_refusal()
    {
        // Half of the answer is there, and handing it over as if it were all of it
        // would be a lie nobody can see.
        var (acyka, _) = Client(
            [Said(200, """{"data":{"genres":null},"errors":[{"message":"a service is away"}]}""")],
            new Options { Retries = 0 });
        await Assert.ThrowsAsync<ServerException>(() => acyka.GenresAsync());
    }

    [Fact]
    public async Task Something_missing_and_something_hidden_are_told_apart()
    {
        var (acyka, _) = Client([Ok("""{"anime":null}"""), Ok("""{"anime":{"characters":null}}""")]);
        await Assert.ThrowsAsync<NotFoundException>(() => acyka.AnimeCharactersAsync("a1"));
        var hidden = await Assert.ThrowsAsync<NotAllowedException>(() => acyka.AnimeCharactersAsync("a1"));
        Assert.Equal("anime.characters", hidden.Field("field"));
    }

    [Fact]
    public async Task A_change_is_not_sent_twice_after_a_502()
    {
        // It may have been written, and nobody here can tell.
        var (acyka, handler) = Client([No(502, "INTERNAL")]);
        await Assert.ThrowsAsync<ServerException>(() => acyka.CreatePostAsync("hello"));
        Assert.Single(handler.Asked);
    }

    [Fact]
    public async Task A_question_of_your_own_comes_back_whole()
    {
        var (acyka, _) = Client([Ok("""{"count":7}""")]);
        var data = await acyka.AskAsync("{ count }");
        Assert.Equal(7, data.GetProperty("count").GetInt32());
    }

    [Theory]
    [InlineData(400, "BAD_QUERY", typeof(InvalidException))]
    [InlineData(400, "TOO_EXPENSIVE", typeof(InvalidException))]
    [InlineData(401, "UNAUTHENTICATED", typeof(UnauthenticatedException))]
    [InlineData(403, "NOT_ALLOWED", typeof(NotAllowedException))]
    [InlineData(403, "MISSING_SCOPE", typeof(MissingScopeException))]
    [InlineData(404, "NOT_FOUND", typeof(NotFoundException))]
    [InlineData(500, "INTERNAL", typeof(ServerException))]
    public async Task A_refusal_becomes_a_type(int status, string code, Type kind)
    {
        // Twice, because a 401 is refreshed once and retried once. The others never
        // reach the second.
        var (acyka, _) = Client([No(status, code), No(status, code)], new Options { Retries = 0 });

        var refused = (AcykaException)await Assert.ThrowsAsync(kind, () => acyka.GenresAsync());
        // a word to switch on, a sentence to read, and a page to go to
        Assert.Equal((code, "A sentence.", $"https://acyka.dev/{code}"), (refused.Code, refused.Message, refused.Docs));
        Assert.StartsWith($"({code}, asking for genres) ", refused.ToString());
    }

    [Fact]
    public async Task A_missing_permission_says_which()
    {
        var (acyka, _) = Client(
            [No(403, "MISSING_SCOPE", ""","scope":"lists:read" """)],
            new Options { Retries = 0 });

        // whoever only cares that it was refused catches both
        var refused = await Assert.ThrowsAnyAsync<NotAllowedException>(() => acyka.ViewerListsAsync());
        Assert.Equal("lists:read", Assert.IsType<MissingScopeException>(refused).Scope);
        // refreshing will not help, so it is not worth retrying
        Assert.False(refused.Retryable);
    }

    [Fact]
    public async Task An_answer_that_is_not_json_still_becomes_the_right_type()
    {
        // A proxy's own 502 is html, and a parse error there would tell the
        // caller nothing about what happened.
        var (acyka, _) = Client(
            [new HttpResponseMessage(HttpStatusCode.BadGateway) { Content = new StringContent("<html>502</html>") }],
            new Options { Retries = 0 });

        var refused = await Assert.ThrowsAsync<ServerException>(() => acyka.GenresAsync());
        Assert.Equal(502, refused.Status);
        Assert.True(refused.Retryable);
    }

    [Fact]
    public async Task A_429_waits_as_long_as_retry_after_said_and_then_succeeds()
    {
        var (acyka, handler) = Client([
            No(429, "RATE_LIMITED", "", ("Retry-After", "1")),
            Ok("""{"genres":["Drama"]}"""),
        ]);

        var started = DateTimeOffset.UtcNow;
        var genres = await acyka.GenresAsync();
        var took = DateTimeOffset.UtcNow - started;

        Assert.Equal(["Drama"], genres);
        Assert.Equal(2, handler.Asked.Count);
        // The server's own number rather than a guess: too little and it is
        // refused again, too much and the client waits for nothing.
        Assert.True(took >= TimeSpan.FromMilliseconds(900), $"{took}");
        Assert.True(took < TimeSpan.FromSeconds(3), $"{took}");
    }

    [Fact]
    public async Task A_wait_past_the_ceiling_is_raised_rather_than_slept_through()
    {
        // Waiting a whole window inside one call looks exactly like a hang to
        // whoever is waiting on it.
        var (acyka, handler) = Client(
            [No(429, "RATE_LIMITED", "", ("Retry-After", "60"))],
            new Options { MaxWait = TimeSpan.FromSeconds(1) });

        var refused = await Assert.ThrowsAsync<RateLimitedException>(() => acyka.GenresAsync());
        Assert.Equal(60, refused.RetryAfter);
        Assert.Single(handler.Asked);
    }

    [Fact]
    public async Task The_pace_the_server_sets_is_readable_afterwards()
    {
        var seen = new List<Pace>();
        var (acyka, _) = Client(
            [Ok("""{"genres":[]}""",
                ("X-RateLimit-Limit", "60"),
                ("X-RateLimit-Remaining", "58"),
                ("X-RateLimit-Reset", "31"),
                ("X-Query-Cost", "12"))],
            new Options { OnPace = seen.Add });

        await acyka.GenresAsync();

        Assert.Equal(new Pace(60, 58, 31, 12), acyka.Pace);
        Assert.Equal([new Pace(60, 58, 31, 12)], seen);
    }

    [Fact]
    public async Task A_refusal_on_its_merits_is_not_retried()
    {
        var (acyka, handler) = Client([No(400, "TOO_EXPENSIVE")]);
        await Assert.ThrowsAsync<InvalidException>(
            () => acyka.GenresAsync());
        Assert.Single(handler.Asked);
    }

    /// <summary>An auth that hands out a new token each time it is forgotten.</summary>
    private sealed class Renewing : IAuth
    {
        private int _n;

        public int Refreshes { get; private set; }

        public Task<string> FreshAsync(CancellationToken cancellationToken = default) =>
            Task.FromResult($"acya_{_n}");

        public void Forget()
        {
            _n += 1;
            Refreshes += 1;
        }
    }

    [Fact]
    public async Task A_token_that_expired_mid_flight_is_refreshed_once_and_retried_once()
    {
        var auth = new Renewing();
        var (acyka, handler) = Client(
            [No(401, "UNAUTHENTICATED"), Ok("""{"genres":[]}""")],
            new Options { Retries = 0 },
            auth);

        await acyka.GenresAsync();

        Assert.Equal(1, auth.Refreshes);
        Assert.Equal(
            ["Bearer acya_0", "Bearer acya_1"],
            handler.Asked.Select(r => r.Headers.Authorization!.ToString()));
    }

    [Fact]
    public async Task And_a_second_401_is_raised_rather_than_refreshed_again()
    {
        // The credential is wrong rather than stale; refreshing produces the
        // same one and the loop would never end.
        var auth = new Renewing();
        var (acyka, handler) = Client(
            [
                No(401, "UNAUTHENTICATED"),
                No(401, "UNAUTHENTICATED"),
            ],
            new Options { Retries = 0 },
            auth);

        await Assert.ThrowsAsync<UnauthenticatedException>(() => acyka.GenresAsync());
        Assert.Equal(1, auth.Refreshes);
        Assert.Equal(2, handler.Asked.Count);
    }

    [Fact]
    public async Task A_list_is_walked_to_its_end_and_not_past_it()
    {
        var (acyka, handler) = Client([Ok(Catalog([1, 2], next: "b")), Ok(Catalog([3, 4]))]);

        var seen = new List<string>();
        await foreach (var anime in acyka.CatalogAllAsync(first: 2))
        {
            seen.Add(anime.Id);
        }

        Assert.Equal(["1", "2", "3", "4"], seen);
        // A full last page is not a reason to ask again: the server said it is the last.
        Assert.Equal(["""{"first":2}""", """{"first":2,"after":"b"}"""], handler.Bodies.Select(Variables));
    }

    [Fact]
    public async Task A_person_whose_token_was_refused_is_not_signed_out()
    {
        // What is thrown away is the token that was refused, and not the one that
        // gets another.
        var oauth = new Scripted(new Queue<HttpResponseMessage>(
            [Said(200, """{"access_token":"acya_new","refresh_token":"acyr_new","expires_in":3600}""")]));
        var kept = new List<Tokens>();
        var auth = new UserToken(
            "acy_x",
            new Tokens("acya_old", RefreshToken: "acyr_old"),
            keep: kept.Add,
            http: new HttpClient(oauth));
        var (acyka, handler) = Client([No(401, "UNAUTHENTICATED"), Ok("""{"genres":["Drama"]}""")], auth: auth);

        Assert.Equal(["Drama"], await acyka.GenresAsync());
        Assert.Contains("refresh_token=acyr_old", oauth.Bodies.Single());
        Assert.Equal("acyr_new", kept.Single().RefreshToken);
        Assert.Equal(
            ["Bearer acya_old", "Bearer acya_new"],
            handler.Asked.Select(r => r.Headers.Authorization!.ToString()));
    }

    [Fact]
    public async Task One_http_client_can_serve_several_people()
    {
        // A server keeps one `HttpClient` and makes a client of ours for each person.
        // One that has already sent something refuses to have its timeout changed.
        var http = new HttpClient(new Scripted(new Queue<HttpResponseMessage>(
            [Ok("""{"genres":[]}"""), Ok("""{"genres":[]}""")])));
        await new AcykaClient("acya_one", http: http).GenresAsync();
        await new AcykaClient("acya_two", http: http).GenresAsync();
    }
}
