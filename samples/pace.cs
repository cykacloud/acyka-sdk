using Acyka;

namespace Samples;

public static class Pacing
{
    public static AcykaClient Run(string clientId, string clientSecret, Action<long?> gauge)
    {
        // show
        var acyka = new AcykaClient(clientId, clientSecret, options: new Options
        {
            Retries = 3, // 0 turns it off
            MaxWait = TimeSpan.FromSeconds(65), // a longer wait is a RateLimitedException instead
            OnPace = pace => gauge(pace.Remaining),
        });
        // end
        return acyka;
    }
}
