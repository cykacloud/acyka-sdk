using Acyka;

namespace Samples;

public static class Walk
{
    public static async Task Run(AcykaClient acyka)
    {
        // show
        await foreach (var anime in acyka.CatalogAllAsync(genres: ["Drama"], minScore: 8))
        {
            Console.WriteLine(anime.Name);
        }

        // or a page by hand: `Next` goes back as `after`
        var page = await acyka.CatalogAsync(genres: ["Drama"], first: 20);
        if (page.Next is not null)
        {
            page = await acyka.CatalogAsync(genres: ["Drama"], first: 20, after: page.Next);
        }
        // end
    }
}
