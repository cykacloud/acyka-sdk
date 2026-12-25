using System.Text.Json;

namespace Acyka;

/// <summary>
/// One type to a refusal, out of the closed list the server keeps.
///
/// Every refusal is a sentence somebody can read and a word a program can switch on:
/// <c>This token cannot read lists.</c> and <c>MISSING_SCOPE</c>. Catch the class you
/// can do something about; show or log the <c>Message</c>; follow <see cref="Docs"/>
/// when neither is enough.
/// </summary>
public class AcykaException : Exception
{
    internal AcykaException(int status, string message, JsonElement detail, string operation, Exception? inner = null)
        : base(message, inner)
    {
        Status = status;
        Detail = detail;
        Operation = operation;
    }

    /// <summary>
    /// The word: <c>NOT_FOUND</c>, <c>MISSING_SCOPE</c>, <c>RATE_LIMITED</c>… Empty
    /// when whatever answered was not the API.
    /// </summary>
    public string Code => Field("code") ?? string.Empty;

    /// <summary>The HTTP status that goes with it, 0 when nothing answered.</summary>
    public int Status { get; }

    /// <summary>What came beside the sentence: the scope, the field, the seconds.</summary>
    public JsonElement Detail { get; }

    /// <summary>The method that was refused, for a log that has to be read six months later.</summary>
    public string Operation { get; }

    /// <summary>The page on acyka.dev that explains this refusal.</summary>
    public string? Docs => Field("docs");

    /// <summary>Whether asking again could plausibly answer differently.</summary>
    public virtual bool Retryable => false;

    /// <summary>A named string out of <see cref="Detail"/>, where there is one.</summary>
    public string? Field(string name) => Core.Text(Detail, name);

    public override string ToString() =>
        $"({(Code.Length > 0 ? Code : Status.ToString(System.Globalization.CultureInfo.InvariantCulture))}, asking for {Operation}) {base.ToString()}";
}

/// <summary>No token, one that has expired, or one whose application was switched off.</summary>
public sealed class UnauthenticatedException : AcykaException
{
    internal UnauthenticatedException(string message, JsonElement detail, string operation)
        : base(401, message, detail, operation) { }
}

/// <summary>The person may not do this, or keeps what was asked for to themselves.</summary>
public class NotAllowedException : AcykaException
{
    internal NotAllowedException(string message, JsonElement detail, string operation)
        : base(403, message, detail, operation) { }
}

/// <summary>
/// The token is good and does not carry what this needs.
///
/// Refreshing will not help: the new token carries the same permissions. Ask the
/// person again, with <see cref="Scope"/> added.
/// </summary>
public sealed class MissingScopeException : NotAllowedException
{
    internal MissingScopeException(string message, JsonElement detail, string operation)
        : base(message, detail, operation) { }

    /// <summary>The permission that was missing.</summary>
    public string? Scope => Field("scope");
}

/// <summary>There is nothing there, or there is and it is not for whoever is asking.</summary>
public sealed class NotFoundException : AcykaException
{
    internal NotFoundException(string message, JsonElement detail, string operation)
        : base(404, message, detail, operation) { }
}

/// <summary>
/// The question is wrong or costs too much, or one of its values is wrong:
/// <c>Field("field")</c> says which, where it is one.
/// </summary>
public sealed class InvalidException : AcykaException
{
    internal InvalidException(int status, string message, JsonElement detail, string operation)
        : base(status, message, detail, operation) { }
}

/// <summary>
/// The minute is spent.
///
/// The client waits by itself, so this arrives only when the retries have run out or
/// the wait is longer than <see cref="Options.MaxWait"/>.
/// </summary>
public sealed class RateLimitedException : AcykaException
{
    internal RateLimitedException(string message, JsonElement detail, string operation, int retryAfter)
        : base(429, message, detail, operation)
    {
        RetryAfter = retryAfter;
    }

    /// <summary>Seconds until it is worth asking again.</summary>
    public int RetryAfter { get; }

    public override bool Retryable => true;
}

/// <summary>Something broke on our side, or in front of it.</summary>
public sealed class ServerException : AcykaException
{
    internal ServerException(int status, string message, JsonElement detail, string operation)
        : base(status, message, detail, operation) { }

    public override bool Retryable => true;
}

/// <summary>A status this client has no name for, which is a server that has grown one.</summary>
public sealed class UnexpectedException : AcykaException
{
    internal UnexpectedException(int status, string message, JsonElement detail, string operation)
        : base(status, message, detail, operation) { }
}

/// <summary>Nothing answered: a socket, a timeout, a proxy.</summary>
public sealed class UnreachableException : AcykaException
{
    internal UnreachableException(string operation, Exception inner)
        : base(0, "The API did not answer.", Refusals.Word("UNREACHABLE"), operation, inner) { }

    public override bool Retryable => true;
}

/// <summary>
/// The answer arrived and was not the shape the schema says.
///
/// Its own type rather than folded into <see cref="UnreachableException"/>, because
/// the two mean opposite things about what to do next: a socket is worth retrying and
/// a shape that does not parse never will be.
/// </summary>
public sealed class MalformedException : AcykaException
{
    internal MalformedException(string operation, Exception inner)
        : base(0, "The API answered something this client could not read.", Refusals.Word("MALFORMED"), operation, inner) { }
}

/// <summary>The door that hands out tokens refused, as RFC 6749 names it.</summary>
public sealed class OauthException : Exception
{
    internal OauthException(string error, string? description)
        : base(description is null ? error : $"{error}: {description}")
    {
        Error = error;
        Description = description;
    }

    public string Error { get; }

    public string? Description { get; }
}

/// <summary>What the server said about the caller's minute.</summary>
/// <param name="Reset">seconds until the window turns</param>
/// <param name="Cost">what the question cost</param>
public readonly record struct Pace(long? Limit = null, long? Remaining = null, long? Reset = null, long? Cost = null);

internal static class Refusals
{
    internal static JsonElement Word(string code) => JsonSerializer.SerializeToElement(new { code });

    /// <summary>What a word stands for, and the answer's own status when there is no word.</summary>
    internal static int StatusOf(JsonElement detail, int http) => Core.Text(detail, "code") switch
    {
        "UNAUTHENTICATED" => 401,
        "MISSING_SCOPE" or "NOT_ALLOWED" => 403,
        "NOT_FOUND" => 404,
        "INVALID" or "BAD_QUERY" or "TOO_EXPENSIVE" => 400,
        "RATE_LIMITED" => 429,
        "INTERNAL" => 500,
        _ => http >= 400 ? http : 502,
    };

    internal static AcykaException Of(int status, string message, JsonElement detail, string operation, int retryAfter) =>
        status switch
        {
            400 or 422 => new InvalidException(status, message, detail, operation),
            401 => new UnauthenticatedException(message, detail, operation),
            403 when Core.Text(detail, "code") == "MISSING_SCOPE" => new MissingScopeException(message, detail, operation),
            403 => new NotAllowedException(message, detail, operation),
            404 => new NotFoundException(message, detail, operation),
            429 => new RateLimitedException(message, detail, operation, retryAfter),
            >= 500 => new ServerException(status, message, detail, operation),
            _ => new UnexpectedException(status, message, detail, operation),
        };
}
