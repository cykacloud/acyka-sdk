using Acyka;

namespace Samples;

public static class Ask
{
    public static async Task Run(AcykaClient acyka)
    {
        // show
        var data = await acyka.AskAsync(
            "query Watch($id: Int!) { anime(shikimoriId: $id) { name(lang: EN) episodes } }",
            new Dictionary<string, object?> { ["id"] = 52991 });
        Console.WriteLine(data.GetProperty("anime").GetProperty("name"));
        // end
    }
}
