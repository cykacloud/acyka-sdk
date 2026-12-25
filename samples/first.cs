// show
using Acyka;

// end
namespace Samples;

public static class First
{
    public static async Task Run()
    {
        // show
        var acyka = new AcykaClient(
            Environment.GetEnvironmentVariable("ACYKA_ID")!,
            Environment.GetEnvironmentVariable("ACYKA_SECRET")!);

        var anime = await acyka.AnimeAsync(shikimoriId: 52991);
        Console.WriteLine($"{anime.Name} {anime.Year} {anime.Score.Value}");
        // end
    }
}
