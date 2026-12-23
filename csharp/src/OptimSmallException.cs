using System.Text;

namespace RiceMath.OptimSmall;

/// <summary>The kind of an error of the library.</summary>
public enum ErrorKind
{
    /// <summary>An input is invalid.</summary>
    InvalidInput = 1,

    /// <summary>A starting function value is not finite.</summary>
    NonFiniteValue = 2,

    /// <summary>An iteration or evaluation limit was reached.</summary>
    IterationLimit = 3,

    /// <summary>A matrix pivot is not positive.</summary>
    NotPositiveDefinite = 4,

    /// <summary>A required pointer is null.</summary>
    NullPointer = 5,

    /// <summary>The native call panicked.</summary>
    Panic = 6,

    /// <summary>An unrecognized core error.</summary>
    UnknownError = 7,
}

/// <summary>Thrown when the library rejects an input or stops at a limit.</summary>
public sealed class OptimSmallException : Exception
{
    internal OptimSmallException(ErrorKind kind, int position, string field, string reason, ulong? expected, ulong? found, ulong? index, double? expectedValue, double? foundValue)
        : base(Describe(kind, field, reason))
    {
        Kind = kind;
        Position = position;
        Field = field;
        Reason = reason;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
    }

    /// <summary>Gets the kind of the error.</summary>
    public ErrorKind Kind { get; }

    /// <summary>Gets the place of the argument, counted from 0, or -1 when the library gives none.</summary>
    public int Position { get; }

    /// <summary>Gets the name of the input that is wrong.</summary>
    public string Field { get; }

    /// <summary>Gets the reason in words.</summary>
    public string Reason { get; }

    /// <summary>Gets the number that the library expected, or null.</summary>
    public ulong? Expected { get; }

    /// <summary>Gets the number that the library found, or null.</summary>
    public ulong? Found { get; }

    /// <summary>Gets the index of the wrong entry, or null.</summary>
    public ulong? Index { get; }

    /// <summary>Gets the value that the library expected, or null.</summary>
    public double? ExpectedValue { get; }

    /// <summary>Gets the value that the library found, or null.</summary>
    public double? FoundValue { get; }

    internal static unsafe OptimSmallException FromStatus(int status, NativeDetail* d)
    {
        int code = status & 255;
        var kind = code is >= 1 and <= 7 ? (ErrorKind)code : ErrorKind.UnknownError;
        int position = (status >> 8) - 1;
        uint set = d->Set;
        string field = Text(d->Field, 32);
        string reason = Text(d->Reason, 128);
        return new OptimSmallException(
            kind,
            position,
            field,
            reason,
            (set & 1) != 0 ? d->Expected : null,
            (set & 2) != 0 ? d->Found : null,
            (set & 4) != 0 ? d->Index : null,
            (set & 8) != 0 ? d->ExpectedValue : null,
            (set & 16) != 0 ? d->FoundValue : null);
    }

    private static unsafe string Text(byte* p, int max)
    {
        int n = 0;
        while (n < max && p[n] != 0)
        {
            n++;
        }

        return Encoding.UTF8.GetString(p, n);
    }

    private static string Describe(ErrorKind kind, string field, string reason)
    {
        return field.Length == 0 && reason.Length == 0 ? kind.ToString() : $"{kind}: {field}: {reason}";
    }
}
