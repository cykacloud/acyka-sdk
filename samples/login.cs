using Acyka;

namespace Samples;

public static class Login
{
    public static async Task Run(string clientId, string clientSecret, string code)
    {
        // show
        const string redirectUri = "https://example.com/callback";

        // 1. before you send them: keep `pair.Verifier` and `asked.State` in the session
        var pair = Flows.Pkce();
        var asked = Flows.AuthorizeUrl(
            clientId,
            redirectUri,
            ["profile", "lists:read", "lists:write", "offline_access"],
            pair.Challenge);

        // 2. when they come back, and `state` is the one you kept
        var tokens = await Flows.ExchangeCodeAsync(clientId, code, redirectUri, pair.Verifier, clientSecret);
        // end
        Console.WriteLine($"{asked.Url} {tokens.Scope}");
    }
}
