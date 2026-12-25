// show
using Acyka;

// end
namespace Samples;

public static class Open
{
    public static async Task Run()
    {
        // show
        var acyka = new AcykaClient();
        var anime = await acyka.AnimeAsync(shikimoriId: 52991);
        Console.WriteLine($"{anime.Name} {anime.Episodes}");
        // end
    }
}
