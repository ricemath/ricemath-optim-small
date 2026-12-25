using System.Runtime.InteropServices;

namespace RiceMath.OptimSmall;

/// <summary>Why a search stopped.</summary>
public enum StopReason
{
    /// <summary>The method tolerance was met.</summary>
    Tolerance = 0,

    /// <summary>The gradient tolerance was met.</summary>
    Gradient = 1,

    /// <summary>The step was small.</summary>
    SmallStep = 2,

    /// <summary>No new point could be made.</summary>
    NoProgress = 3,

    /// <summary>An unrecognized stop reason.</summary>
    Unknown = 4,
}

/// <summary>Tolerances and limits (f64).</summary>
public readonly record struct Options(double XtolAbs, double XtolRel, double FtolAbs, double FtolRel, double Gtol, uint MaxIter, uint MaxEvals);

/// <summary>Tolerances and limits (f32).</summary>
public readonly record struct OptionsF32(float XtolAbs, float XtolRel, float FtolAbs, float FtolRel, float Gtol, uint MaxIter, uint MaxEvals);

/// <summary>The result of a search on one variable (f64).</summary>
public readonly record struct Scalar(double X, double Value, double Lo, double Hi, uint Iterations, uint Evaluations, StopReason Stop);

/// <summary>The result of a search on one variable (f32).</summary>
public readonly record struct ScalarF32(float X, float Value, float Lo, float Hi, uint Iterations, uint Evaluations, StopReason Stop);

/// <summary>A downhill bracket (f64).</summary>
public readonly record struct Bracket(double A, double B, double C, double Fa, double Fb, double Fc, uint Evaluations);

/// <summary>A downhill bracket (f32).</summary>
public readonly record struct BracketF32(float A, float B, float C, float Fa, float Fb, float Fc, uint Evaluations);

/// <summary>The result of a search on several variables (f64).</summary>
public readonly record struct Minimum(double Value, uint Iterations, uint Evaluations, uint Jacobians, StopReason Stop);

/// <summary>The result of a search on several variables (f32).</summary>
public readonly record struct MinimumF32(float Value, uint Iterations, uint Evaluations, uint Jacobians, StopReason Stop);

/// <summary>The unknowns of a NNLS or bounded fit, the residual norm, the passes and the number of free unknowns.</summary>
public readonly record struct NnlsResult(double[] X, double ResidualNorm, uint Iterations, int FreeCount);

/// <summary>The float form of <see cref="NnlsResult"/>.</summary>
public readonly record struct NnlsResultF32(float[] X, float ResidualNorm, uint Iterations, int FreeCount);

/// <summary>Numbers and the count of function evaluations that made them.</summary>
public readonly record struct Evaluated<T>(T[] Values, int Evaluations);

/// <summary>A derivative and the count of function evaluations that made it.</summary>
public readonly record struct Derivative<T>(T Value, int Evaluations);

/// <summary>A function of one variable (f64).</summary>
public delegate double Fn1(double x);

/// <summary>A function of one variable (f32).</summary>
public delegate float Fn1F32(float x);

/// <summary>A function of several variables (f64).</summary>
public delegate double FnN(ReadOnlySpan<double> x);

/// <summary>A function and its gradient: writes the gradient into g and returns the value (f64).</summary>
public delegate double FnGrad(ReadOnlySpan<double> x, Span<double> g);

/// <summary>A function and its gradient: writes the gradient into g and returns the value (f32).</summary>
public delegate float FnGradF32(ReadOnlySpan<float> x, Span<float> g);

/// <summary>A function of several variables (f32).</summary>
public delegate float FnNF32(ReadOnlySpan<float> x);

/// <summary>A function that fills a vector from x (f64). The Jacobian is filled row by row.</summary>
public delegate void FnVec(ReadOnlySpan<double> x, Span<double> output);

/// <summary>A function that fills a vector from x (f32). The Jacobian is filled row by row.</summary>
public delegate void FnVecF32(ReadOnlySpan<float> x, Span<float> output);

/// <summary>The error data of the C library.</summary>
[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public fixed byte Field[32];
    public fixed byte Reason[128];
}
