using Acyka;

namespace Samples;

public static class Person
{
    public static async Task Run(string clientId, string clientSecret, Tokens tokens, Keeper Save)
    {
        // show
        var theirs = new AcykaClient(clientId, tokens, clientSecret, keep: Save);

        var me = await theirs.ViewerAsync();
        var anime = await theirs.AnimeAsync(shikimoriId: 52991);

        await theirs.SetStatusAsync(anime.Id, "WATCHING");
        await theirs.SetProgressAsync(anime.Id, episode: 4);
        await theirs.RateAsync(anime.Id, score: 9);
        // end
        Console.WriteLine(me.Nickname);
    }
}
