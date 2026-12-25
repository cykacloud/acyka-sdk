using Acyka;

namespace Samples;

public static class Desktop
{
    public static void Run(string clientId, bool hasAcyka)
    {
        // show
        // your program listens here, and the console has the same address, port and all
        const string redirectUri = "http://127.0.0.1:8400/callback";

        var pair = Flows.Pkce();
        var asked = Flows.AuthorizeUrl(
            clientId,
            redirectUri,
            ["profile", "lists:read"],
            pair.Challenge,
            // the app where there is one, a browser where there is not
            endpoints: hasAcyka ? Endpoints.Native : null);
        // end
        Console.WriteLine(asked.Url);
    }
}
