// show
using Acyka;

// end
namespace Samples;

public static class Webhook
{
    // show
    /// <param name="body">The bytes as they came, before any parsing.</param>
    /// <param name="signature">The <c>X-Acyka-Signature</c> header.</param>
    public static int Receive(byte[] body, string? signature)
    {
        Webhooks.Delivery delivery;
        try
        {
            var secret = Environment.GetEnvironmentVariable("ACYKA_WEBHOOK_SECRET")!;
            delivery = Webhooks.Verify(body, signature, secret);
        }
        catch (BadSignatureException)
        {
            return 400;
        }
        if (delivery.Data is EpisodeAired aired)
        {
            Console.WriteLine($"episode {aired.Episode} of {aired.ShikimoriId}");
        }
        return 204;
    }
    // end
}
