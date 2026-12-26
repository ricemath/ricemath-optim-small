using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.OptimSmall;

/// <summary>The fixed models of <c>OdrFitModel</c>.</summary>
public enum OdrModel : uint
{
    /// <summary>A straight line, b0 + b1 x.</summary>
    Line = 0,

    /// <summary>A polynomial; the degree is the number of parameters minus 1, 0 to 5.</summary>
    Polynomial = 1,

    /// <summary>a exp(b x).</summary>
    Exponential = 2,

    /// <summary>a x^b.</summary>
    Power = 3,

    /// <summary>The circle: x holds the pairs (x, y), y holds zeros; the parameters are the centre and the radius.</summary>
    Circle = 4,
}

public static unsafe partial class OptimSmall
{
    /// <summary>Returns the number of work values that a fit with errors in both axes needs: n points, p parameters, m values of x and q responses.</summary>
    public static int OdrWorkLen(int n, int p, int m, int q)
    {
        return (int)Native.OdrWorkLen((nuint)n, (nuint)p, (nuint)m, (nuint)q);
    }
}

internal static unsafe partial class Native
{
    [LibraryImport(Library, EntryPoint = "rm_optimsmall_odr_work_len")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial nuint OdrWorkLen(nuint n, nuint p, nuint m, nuint q);
}

/// <summary>The result of a fit with errors in both axes. The fitted parameters are in the span that you pass.</summary>
public readonly record struct OdrResult(double S, double Scale, ulong Dof, uint Iterations, uint Evaluations, StopReason Stop, double[] Delta, double[] Cov);

/// <summary>The model of a fit with errors in both axes: writes the q values at one point x (m values) for the parameters beta.</summary>
public delegate void FnOdr(ReadOnlySpan<double> x, ReadOnlySpan<double> beta, Span<double> output);

/// <summary>The derivatives of the model: g is q rows of p (with respect to beta), xd is q rows of m (with respect to x).</summary>
public delegate void FnOdrDeriv(ReadOnlySpan<double> x, ReadOnlySpan<double> beta, Span<double> g, Span<double> xd);

[StructLayout(LayoutKind.Sequential)]
internal struct NativeOdr
{
    public double S;
    public double Scale;
    public ulong Dof;
    public uint Iterations;
    public uint Evaluations;
    public int Stop;
}

internal static unsafe partial class Native
{
    [LibraryImport(Library, EntryPoint = "rm_optimsmall_odr_fit")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int OdrFit(delegate* unmanaged[Cdecl]<double*, nuint, double*, nuint, double*, nuint, nint, void> model, delegate* unmanaged[Cdecl]<double*, nuint, double*, nuint, double*, nuint, double*, nuint, nint, void> deriv, nint ctx, nuint n, nuint m, nuint q, double* x, nuint x_len, double* y, nuint y_len, double* sigma_x, nuint sigma_x_len, double* sigma_y, nuint sigma_y_len, double* beta, nuint beta_len, double* delta, nuint delta_len, double* cov, nuint cov_len, Options* options, double* work, nuint work_len, NativeOdr* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_odr_fit_cov")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int OdrFitCov(delegate* unmanaged[Cdecl]<double*, nuint, double*, nuint, double*, nuint, nint, void> model, delegate* unmanaged[Cdecl]<double*, nuint, double*, nuint, double*, nuint, double*, nuint, nint, void> deriv, nint ctx, nuint n, nuint m, nuint q, double* x, nuint x_len, double* y, nuint y_len, double* err_cov, nuint err_cov_len, double* beta, nuint beta_len, double* delta, nuint delta_len, double* cov, nuint cov_len, Options* options, double* work, nuint work_len, NativeOdr* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_odr_fit_fd")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int OdrFitFd(delegate* unmanaged[Cdecl]<double*, nuint, double*, nuint, double*, nuint, nint, void> model, nint ctx, nuint n, nuint m, nuint q, double* x, nuint x_len, double* y, nuint y_len, double* sigma_x, nuint sigma_x_len, double* sigma_y, nuint sigma_y_len, double* beta, nuint beta_len, double* delta, nuint delta_len, double* cov, nuint cov_len, Options* options, double* work, nuint work_len, NativeOdr* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_odr_fit_implicit")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int OdrFitImplicit(delegate* unmanaged[Cdecl]<double*, nuint, double*, nuint, double*, nuint, nint, void> model, delegate* unmanaged[Cdecl]<double*, nuint, double*, nuint, double*, nuint, double*, nuint, nint, void> deriv, nint ctx, nuint n, nuint m, nuint q, double* x, nuint x_len, double* y, nuint y_len, double* sigma_x, nuint sigma_x_len, double* sigma_y, nuint sigma_y_len, double* beta, nuint beta_len, double* delta, nuint delta_len, double* cov, nuint cov_len, Options* options, double* work, nuint work_len, NativeOdr* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_odr_fixed")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int OdrFixed(delegate* unmanaged[Cdecl]<double*, nuint, double*, nuint, double*, nuint, nint, void> model, delegate* unmanaged[Cdecl]<double*, nuint, double*, nuint, double*, nuint, double*, nuint, nint, void> deriv, nint ctx, nuint n, nuint m, nuint q, double* x, nuint x_len, double* y, nuint y_len, double* sigma_x, nuint sigma_x_len, double* sigma_y, nuint sigma_y_len, byte* fixed_, nuint fixed_len, double* lower, nuint lower_len, double* upper, nuint upper_len, double* beta, nuint beta_len, double* delta, nuint delta_len, double* cov, nuint cov_len, Options* options, double* work, nuint work_len, NativeOdr* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_odr_fit_model")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int OdrFitModel(uint model, nuint n, double* x, nuint x_len, double* y, nuint y_len, double* sigma_x, nuint sigma_x_len, double* sigma_y, nuint sigma_y_len, double* beta, nuint beta_len, double* delta, nuint delta_len, double* cov, nuint cov_len, Options* options, double* work, nuint work_len, NativeOdr* out_, NativeDetail* detail);
}

public static unsafe partial class OptimSmall
{
    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    private static void UpOdr(double* x, nuint m, double* beta, nuint p, double* o, nuint q, nint ctx)
    {
        var s = (State)GCHandle.FromIntPtr(ctx).Target!;
        var output = new Span<double>(o, (int)q);
        if (s.Pending is null)
        {
            try
            {
                ((FnOdr)s.F!)(new ReadOnlySpan<double>(x, (int)m), new ReadOnlySpan<double>(beta, (int)p), output);
                return;
            }
            catch (Exception e)
            {
                s.Pending = e;
            }
        }

        output.Fill(double.NaN);
    }

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    private static void UpOdrDeriv(double* x, nuint m, double* beta, nuint p, double* g, nuint gl, double* xd, nuint xl, nint ctx)
    {
        var s = (State)GCHandle.FromIntPtr(ctx).Target!;
        var gs = new Span<double>(g, (int)gl);
        var xs = new Span<double>(xd, (int)xl);
        if (s.Pending is null)
        {
            try
            {
                ((FnOdrDeriv)s.G!)(new ReadOnlySpan<double>(x, (int)m), new ReadOnlySpan<double>(beta, (int)p), gs, xs);
                return;
            }
            catch (Exception e)
            {
                s.Pending = e;
            }
        }

        gs.Fill(double.NaN);
        xs.Fill(double.NaN);
    }

    private static OdrResult Odr(int kind, FnOdr? model, FnOdrDeriv? deriv, uint fixedModel, int n, int m, int q, ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> a, ReadOnlySpan<double> b, ReadOnlySpan<bool> fixedFlags, ReadOnlySpan<double> lower, ReadOnlySpan<double> upper, Span<double> beta, Options options)
    {
        var st = new State(model, deriv);
        var h = GCHandle.Alloc(st);
        int p = beta.Length;
        var delta = new double[Math.Max(0, n) * Math.Max(0, m)];
        var cov = new double[p * p];
        long wl = (long)OdrWorkLen(Math.Max(0, n), p, Math.Max(0, m), Math.Max(0, q));
        var work = new double[wl > 100_000_000 ? 0 : wl];
        var flags = new byte[fixedFlags.Length];
        for (int i = 0; i < flags.Length; i++)
        {
            flags[i] = fixedFlags[i] ? (byte)1 : (byte)0;
        }

        NativeOdr r = default;
        NativeDetail d = default;
        double dd = default;
        byte bd = default;
        try
        {
            fixed (double* px_ = x, py_ = y, pa_ = a, pb_ = b, plo_ = lower, pup_ = upper, pbeta_ = beta, pdl_ = delta, pcv_ = cov, pw_ = work)
            fixed (byte* pf_ = flags)
            {
                var px = Nz(px_, &dd);
                var py = Nz(py_, &dd);
                var pa = Nz(pa_, &dd);
                var pb = Nz(pb_, &dd);
                var plo = Nz(plo_, &dd);
                var pup = Nz(pup_, &dd);
                var pbeta = Nz(pbeta_, &dd);
                var pdl = Nz(pdl_, &dd);
                var pcv = Nz(pcv_, &dd);
                var pw = Nz(pw_, &dd);
                var pf = pf_ == null ? &bd : pf_;
                var ctx = GCHandle.ToIntPtr(h);
                var fm = (delegate* unmanaged[Cdecl]<double*, nuint, double*, nuint, double*, nuint, nint, void>)&UpOdr;
                var fd = deriv is null ? null : (delegate* unmanaged[Cdecl]<double*, nuint, double*, nuint, double*, nuint, double*, nuint, nint, void>)&UpOdrDeriv;
                int s = kind switch
                {
                    0 => Native.OdrFit(fm, fd, ctx, (nuint)n, (nuint)m, (nuint)q, px, (nuint)x.Length, py, (nuint)y.Length, pa, (nuint)a.Length, pb, (nuint)b.Length, pbeta, (nuint)p, pdl, (nuint)delta.Length, pcv, (nuint)cov.Length, &options, pw, (nuint)work.Length, &r, &d),
                    1 => Native.OdrFitCov(fm, fd, ctx, (nuint)n, (nuint)m, (nuint)q, px, (nuint)x.Length, py, (nuint)y.Length, pa, (nuint)a.Length, pbeta, (nuint)p, pdl, (nuint)delta.Length, pcv, (nuint)cov.Length, &options, pw, (nuint)work.Length, &r, &d),
                    2 => Native.OdrFitFd(fm, ctx, (nuint)n, (nuint)m, (nuint)q, px, (nuint)x.Length, py, (nuint)y.Length, pa, (nuint)a.Length, pb, (nuint)b.Length, pbeta, (nuint)p, pdl, (nuint)delta.Length, pcv, (nuint)cov.Length, &options, pw, (nuint)work.Length, &r, &d),
                    3 => Native.OdrFitImplicit(fm, fd, ctx, (nuint)n, (nuint)m, (nuint)q, px, (nuint)x.Length, py, (nuint)y.Length, pa, (nuint)a.Length, pb, (nuint)b.Length, pbeta, (nuint)p, pdl, (nuint)delta.Length, pcv, (nuint)cov.Length, &options, pw, (nuint)work.Length, &r, &d),
                    4 => Native.OdrFixed(fm, fd, ctx, (nuint)n, (nuint)m, (nuint)q, px, (nuint)x.Length, py, (nuint)y.Length, pa, (nuint)a.Length, pb, (nuint)b.Length, pf, (nuint)flags.Length, plo, (nuint)lower.Length, pup, (nuint)upper.Length, pbeta, (nuint)p, pdl, (nuint)delta.Length, pcv, (nuint)cov.Length, &options, pw, (nuint)work.Length, &r, &d),
                    _ => Native.OdrFitModel(fixedModel, (nuint)n, px, (nuint)x.Length, py, (nuint)y.Length, pa, (nuint)a.Length, pb, (nuint)b.Length, pbeta, (nuint)p, pdl, (nuint)delta.Length, pcv, (nuint)cov.Length, &options, pw, (nuint)work.Length, &r, &d),
                };
                Finish(s, &d, st);
            }
        }
        finally
        {
            h.Free();
        }

        return new OdrResult(r.S, r.Scale, r.Dof, r.Iterations, r.Evaluations, (StopReason)r.Stop, delta, cov);
    }

    /// <summary>Fits a model with errors in x and in y. x is n points of m values, y is n points of q values; sigmaX and sigmaY have the same shapes. beta holds the start values and the fitted values after the call.</summary>
    public static OdrResult OdrFit(FnOdr model, FnOdrDeriv deriv, int n, int m, int q, ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> sigmaX, ReadOnlySpan<double> sigmaY, Span<double> beta, Options options)
    {
        return Odr(0, model, deriv, 0, n, m, q, x, y, sigmaX, sigmaY, default, default, default, beta, options);
    }

    /// <summary>Fits a model with errors in x and in y; errCov is the covariance of the errors of each point, n blocks of side m + q.</summary>
    public static OdrResult OdrFitCov(FnOdr model, FnOdrDeriv deriv, int n, int m, int q, ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> errCov, Span<double> beta, Options options)
    {
        return Odr(1, model, deriv, 0, n, m, q, x, y, errCov, default, default, default, default, beta, options);
    }

    /// <summary>Fits a model with errors in x and in y with no derivatives (finite differences).</summary>
    public static OdrResult OdrFitFd(FnOdr model, int n, int m, int q, ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> sigmaX, ReadOnlySpan<double> sigmaY, Span<double> beta, Options options)
    {
        return Odr(2, model, null, 0, n, m, q, x, y, sigmaX, sigmaY, default, default, default, beta, options);
    }

    /// <summary>Fits an implicit model (zero on the curve) with errors in x and in y.</summary>
    public static OdrResult OdrFitImplicit(FnOdr model, FnOdrDeriv deriv, int n, int m, int q, ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> sigmaX, ReadOnlySpan<double> sigmaY, Span<double> beta, Options options)
    {
        return Odr(3, model, deriv, 0, n, m, q, x, y, sigmaX, sigmaY, default, default, default, beta, options);
    }

    /// <summary>Fits a model with some parameters fixed and with bounds; fixed, lower and upper have one value for each parameter.</summary>
    public static OdrResult OdrFixed(FnOdr model, FnOdrDeriv deriv, int n, int m, int q, ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> sigmaX, ReadOnlySpan<double> sigmaY, ReadOnlySpan<bool> fixedParameters, ReadOnlySpan<double> lower, ReadOnlySpan<double> upper, Span<double> beta, Options options)
    {
        return Odr(4, model, deriv, 0, n, m, q, x, y, sigmaX, sigmaY, fixedParameters, lower, upper, beta, options);
    }

    /// <summary>Fits a fixed model (a line, a polynomial, a exp(b x), a x^b or the circle) with errors in x and in y.</summary>
    public static OdrResult OdrFitModel(OdrModel model, int n, ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> sigmaX, ReadOnlySpan<double> sigmaY, Span<double> beta, Options options)
    {
        return Odr(5, null, null, (uint)model, n, model == OdrModel.Circle ? 2 : 1, 1, x, y, sigmaX, sigmaY, default, default, default, beta, options);
    }
}
