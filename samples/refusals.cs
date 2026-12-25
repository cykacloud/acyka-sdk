using Acyka;

namespace Samples;

public static class Refusals
{
    public static async Task Run(AcykaClient theirs)
    {
        // show
        try
        {
            await theirs.ListAsync("abc");
        }
        catch (NotFoundException)
        {
            Console.WriteLine("no such list, or it is not theirs to see");
        }
        catch (MissingScopeException refused)
        {
            Console.WriteLine($"ask them again, with {refused.Scope}");
        }
        catch (AcykaException refused)
        {
            Console.WriteLine($"{refused.Code} {refused.Message} {refused.Docs}");
        }
        // end
    }
}
