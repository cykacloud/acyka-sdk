using Acyka;

namespace Samples;

public static class Device
{
    public static async Task Run(string clientId)
    {
        // show
        var started = await Flows.StartDeviceAsync(clientId, ["profile", "lists:read"]);
        Console.WriteLine($"open {started.VerificationUri} and type {started.UserCode}");

        var tokens = await Flows.AwaitDeviceAsync(clientId, started.DeviceCode, started.Interval);
        var theirs = new AcykaClient(clientId, tokens);
        // end
        Console.WriteLine((await theirs.ViewerAsync()).Nickname);
    }
}
