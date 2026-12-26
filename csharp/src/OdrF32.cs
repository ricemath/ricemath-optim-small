using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.OptimSmall;

/// <summary>The result of a fit with errors in both axes. The fitted parameters are in the span that you pass.</summary>
public readonly record struct OdrResultF32(float S, float Scale, ulong Dof, uint Iterations, uint Evaluations, StopReason Stop, float[] Delta, float[] Cov);

/// <summary>The model of a fit with errors in both axes: writes the q values at one point x (m values) for the parameters beta.</summary>
public delegate void FnOdrF32(ReadOnlySpan<float> x, ReadOnlySpan<float> beta, Span<float> output);

/// <summary>The derivatives of the model: g is q rows of p (with respect to beta), xd is q rows of m (with respect to x).</summary>
public delegate void FnOdrDerivF32(ReadOnlySpan<float> x, ReadOnlySpan<float> beta, Span<float> g, Span<float> xd);

[StructLayout(LayoutKind.Sequential)]
internal struct NativeOdrF32
{
    public float S;
    public float Scale;
    public ulong Dof;
    public uint Iterations;
    public uint Evaluations;
    public int Stop;
}

internal static unsafe partial class Native
{
    [LibraryImport(Library, EntryPoint = "rm_optimsmall_odr_fit_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int OdrFitF32(delegate* unmanaged[Cdecl]<float*, nuint, float*, nuint, float*, nuint, nint, void> model, delegate* unmanaged[Cdecl]<float*, nuint, float*, nuint, float*, nuint, float*, nuint, nint, void> deriv, nint ctx, nuint n, nuint m, nuint q, float* x, nuint x_len, float* y, nuint y_len, float* sigma_x, nuint sigma_x_len, float* sigma_y, nuint sigma_y_len, float* beta, nuint beta_len, float* delta, nuint delta_len, float* cov, nuint cov_len, OptionsF32* options, float* work, nuint work_len, NativeOdrF32* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_odr_fit_cov_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int OdrFitCovF32(delegate* unmanaged[Cdecl]<float*, nuint, float*, nuint, float*, nuint, nint, void> model, delegate* unmanaged[Cdecl]<float*, nuint, float*, nuint, float*, nuint, float*, nuint, nint, void> deriv, nint ctx, nuint n, nuint m, nuint q, float* x, nuint x_len, float* y, nuint y_len, float* err_cov, nuint err_cov_len, float* beta, nuint beta_len, float* delta, nuint delta_len, float* cov, nuint cov_len, OptionsF32* options, float* work, nuint work_len, NativeOdrF32* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_odr_fit_fd_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int OdrFitFdF32(delegate* unmanaged[Cdecl]<float*, nuint, float*, nuint, float*, nuint, nint, void> model, nint ctx, nuint n, nuint m, nuint q, float* x, nuint x_len, float* y, nuint y_len, float* sigma_x, nuint sigma_x_len, float* sigma_y, nuint sigma_y_len, float* beta, nuint beta_len, float* delta, nuint delta_len, float* cov, nuint cov_len, OptionsF32* options, float* work, nuint work_len, NativeOdrF32* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_odr_fit_implicit_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int OdrFitImplicitF32(delegate* unmanaged[Cdecl]<float*, nuint, float*, nuint, float*, nuint, nint, void> model, delegate* unmanaged[Cdecl]<float*, nuint, float*, nuint, float*, nuint, float*, nuint, nint, void> deriv, nint ctx, nuint n, nuint m, nuint q, float* x, nuint x_len, float* y, nuint y_len, float* sigma_x, nuint sigma_x_len, float* sigma_y, nuint sigma_y_len, float* beta, nuint beta_len, float* delta, nuint delta_len, float* cov, nuint cov_len, OptionsF32* options, float* work, nuint work_len, NativeOdrF32* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_odr_fixed_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int OdrFixedF32(delegate* unmanaged[Cdecl]<float*, nuint, float*, nuint, float*, nuint, nint, void> model, delegate* unmanaged[Cdecl]<float*, nuint, float*, nuint, float*, nuint, float*, nuint, nint, void> deriv, nint ctx, nuint n, nuint m, nuint q, float* x, nuint x_len, float* y, nuint y_len, float* sigma_x, nuint sigma_x_len, float* sigma_y, nuint sigma_y_len, byte* fixed_, nuint fixed_len, float* lower, nuint lower_len, float* upper, nuint upper_len, float* beta, nuint beta_len, float* delta, nuint delta_len, float* cov, nuint cov_len, OptionsF32* options, float* work, nuint work_len, NativeOdrF32* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_odr_fit_model_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int OdrFitModelF32(uint model, nuint n, float* x, nuint x_len, float* y, nuint y_len, float* sigma_x, nuint sigma_x_len, float* sigma_y, nuint sigma_y_len, float* beta, nuint beta_len, float* delta, nuint delta_len, float* cov, nuint cov_len, OptionsF32* options, float* work, nuint work_len, NativeOdrF32* out_, NativeDetail* detail);
}

public static unsafe partial class OptimSmall
{
    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    private static void UpOdrF32(float* x, nuint m, float* beta, nuint p, float* o, nuint q, nint ctx)
    {
        var s = (State)GCHandle.FromIntPtr(ctx).Target!;
        var output = new Span<float>(o, (int)q);
        if (s.Pending is null)
        {
            try
            {
                ((FnOdrF32)s.F!)(new ReadOnlySpan<float>(x, (int)m), new ReadOnlySpan<float>(beta, (int)p), output);
                return;
            }
            catch (Exception e)
            {
                s.Pending = e;
            }
        }

        output.Fill(float.NaN);
    }

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    private static void UpOdrDerivF32(float* x, nuint m, float* beta, nuint p, float* g, nuint gl, float* xd, nuint xl, nint ctx)
    {
        var s = (State)GCHandle.FromIntPtr(ctx).Target!;
        var gs = new Span<float>(g, (int)gl);
        var xs = new Span<float>(xd, (int)xl);
        if (s.Pending is null)
        {
            try
            {
                ((FnOdrDerivF32)s.G!)(new ReadOnlySpan<float>(x, (int)m), new ReadOnlySpan<float>(beta, (int)p), gs, xs);
                return;
            }
            catch (Exception e)
            {
                s.Pending = e;
            }
        }

        gs.Fill(float.NaN);
        xs.Fill(float.NaN);
    }

    private static OdrResultF32 OdrF32(int kind, FnOdrF32? model, FnOdrDerivF32? deriv, uint fixedModel, int n, int m, int q, ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> a, ReadOnlySpan<float> b, ReadOnlySpan<bool> fixedFlags, ReadOnlySpan<float> lower, ReadOnlySpan<float> upper, Span<float> beta, OptionsF32 options)
    {
        var st = new State(model, deriv);
        var h = GCHandle.Alloc(st);
        int p = beta.Length;
        var delta = new float[Math.Max(0, n) * Math.Max(0, m)];
        var cov = new float[p * p];
        long wl = (long)OdrWorkLen(Math.Max(0, n), p, Math.Max(0, m), Math.Max(0, q));
        var work = new float[wl > 100_000_000 ? 0 : wl];
        var flags = new byte[fixedFlags.Length];
        for (int i = 0; i < flags.Length; i++)
        {
            flags[i] = fixedFlags[i] ? (byte)1 : (byte)0;
        }

        NativeOdrF32 r = default;
        NativeDetail d = default;
        float dd = default;
        byte bd = default;
        try
        {
            fixed (float* px_ = x, py_ = y, pa_ = a, pb_ = b, plo_ = lower, pup_ = upper, pbeta_ = beta, pdl_ = delta, pcv_ = cov, pw_ = work)
            fixed (byte* pf_ = flags)
            {
                var px = NzF32(px_, &dd);
                var py = NzF32(py_, &dd);
                var pa = NzF32(pa_, &dd);
                var pb = NzF32(pb_, &dd);
                var plo = NzF32(plo_, &dd);
                var pup = NzF32(pup_, &dd);
                var pbeta = NzF32(pbeta_, &dd);
                var pdl = NzF32(pdl_, &dd);
                var pcv = NzF32(pcv_, &dd);
                var pw = NzF32(pw_, &dd);
                var pf = pf_ == null ? &bd : pf_;
                var ctx = GCHandle.ToIntPtr(h);
                var fm = (delegate* unmanaged[Cdecl]<float*, nuint, float*, nuint, float*, nuint, nint, void>)&UpOdrF32;
                var fd = deriv is null ? null : (delegate* unmanaged[Cdecl]<float*, nuint, float*, nuint, float*, nuint, float*, nuint, nint, void>)&UpOdrDerivF32;
                int s = kind switch
                {
                    0 => Native.OdrFitF32(fm, fd, ctx, (nuint)n, (nuint)m, (nuint)q, px, (nuint)x.Length, py, (nuint)y.Length, pa, (nuint)a.Length, pb, (nuint)b.Length, pbeta, (nuint)p, pdl, (nuint)delta.Length, pcv, (nuint)cov.Length, &options, pw, (nuint)work.Length, &r, &d),
                    1 => Native.OdrFitCovF32(fm, fd, ctx, (nuint)n, (nuint)m, (nuint)q, px, (nuint)x.Length, py, (nuint)y.Length, pa, (nuint)a.Length, pbeta, (nuint)p, pdl, (nuint)delta.Length, pcv, (nuint)cov.Length, &options, pw, (nuint)work.Length, &r, &d),
                    2 => Native.OdrFitFdF32(fm, ctx, (nuint)n, (nuint)m, (nuint)q, px, (nuint)x.Length, py, (nuint)y.Length, pa, (nuint)a.Length, pb, (nuint)b.Length, pbeta, (nuint)p, pdl, (nuint)delta.Length, pcv, (nuint)cov.Length, &options, pw, (nuint)work.Length, &r, &d),
                    3 => Native.OdrFitImplicitF32(fm, fd, ctx, (nuint)n, (nuint)m, (nuint)q, px, (nuint)x.Length, py, (nuint)y.Length, pa, (nuint)a.Length, pb, (nuint)b.Length, pbeta, (nuint)p, pdl, (nuint)delta.Length, pcv, (nuint)cov.Length, &options, pw, (nuint)work.Length, &r, &d),
                    4 => Native.OdrFixedF32(fm, fd, ctx, (nuint)n, (nuint)m, (nuint)q, px, (nuint)x.Length, py, (nuint)y.Length, pa, (nuint)a.Length, pb, (nuint)b.Length, pf, (nuint)flags.Length, plo, (nuint)lower.Length, pup, (nuint)upper.Length, pbeta, (nuint)p, pdl, (nuint)delta.Length, pcv, (nuint)cov.Length, &options, pw, (nuint)work.Length, &r, &d),
                    _ => Native.OdrFitModelF32(fixedModel, (nuint)n, px, (nuint)x.Length, py, (nuint)y.Length, pa, (nuint)a.Length, pb, (nuint)b.Length, pbeta, (nuint)p, pdl, (nuint)delta.Length, pcv, (nuint)cov.Length, &options, pw, (nuint)work.Length, &r, &d),
                };
                Finish(s, &d, st);
            }
        }
        finally
        {
            h.Free();
        }

        return new OdrResultF32(r.S, r.Scale, r.Dof, r.Iterations, r.Evaluations, (StopReason)r.Stop, delta, cov);
    }

    /// <summary>Fits a model with errors in x and in y. x is n points of m values, y is n points of q values; sigmaX and sigmaY have the same shapes. beta holds the start values and the fitted values after the call.</summary>
    public static OdrResultF32 OdrFitF32(FnOdrF32 model, FnOdrDerivF32 deriv, int n, int m, int q, ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> sigmaX, ReadOnlySpan<float> sigmaY, Span<float> beta, OptionsF32 options)
    {
        return OdrF32(0, model, deriv, 0, n, m, q, x, y, sigmaX, sigmaY, default, default, default, beta, options);
    }

    /// <summary>Fits a model with errors in x and in y; errCov is the covariance of the errors of each point, n blocks of side m + q.</summary>
    public static OdrResultF32 OdrFitCovF32(FnOdrF32 model, FnOdrDerivF32 deriv, int n, int m, int q, ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> errCov, Span<float> beta, OptionsF32 options)
    {
        return OdrF32(1, model, deriv, 0, n, m, q, x, y, errCov, default, default, default, default, beta, options);
    }

    /// <summary>Fits a model with errors in x and in y with no derivatives (finite differences).</summary>
    public static OdrResultF32 OdrFitFdF32(FnOdrF32 model, int n, int m, int q, ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> sigmaX, ReadOnlySpan<float> sigmaY, Span<float> beta, OptionsF32 options)
    {
        return OdrF32(2, model, null, 0, n, m, q, x, y, sigmaX, sigmaY, default, default, default, beta, options);
    }

    /// <summary>Fits an implicit model (zero on the curve) with errors in x and in y.</summary>
    public static OdrResultF32 OdrFitImplicitF32(FnOdrF32 model, FnOdrDerivF32 deriv, int n, int m, int q, ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> sigmaX, ReadOnlySpan<float> sigmaY, Span<float> beta, OptionsF32 options)
    {
        return OdrF32(3, model, deriv, 0, n, m, q, x, y, sigmaX, sigmaY, default, default, default, beta, options);
    }

    /// <summary>Fits a model with some parameters fixed and with bounds; fixed, lower and upper have one value for each parameter.</summary>
    public static OdrResultF32 OdrFixedF32(FnOdrF32 model, FnOdrDerivF32 deriv, int n, int m, int q, ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> sigmaX, ReadOnlySpan<float> sigmaY, ReadOnlySpan<bool> fixedParameters, ReadOnlySpan<float> lower, ReadOnlySpan<float> upper, Span<float> beta, OptionsF32 options)
    {
        return OdrF32(4, model, deriv, 0, n, m, q, x, y, sigmaX, sigmaY, fixedParameters, lower, upper, beta, options);
    }

    /// <summary>Fits a fixed model (a line, a polynomial, a exp(b x), a x^b or the circle) with errors in x and in y.</summary>
    public static OdrResultF32 OdrFitModelF32(OdrModel model, int n, ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> sigmaX, ReadOnlySpan<float> sigmaY, Span<float> beta, OptionsF32 options)
    {
        return OdrF32(5, null, null, (uint)model, n, model == OdrModel.Circle ? 2 : 1, 1, x, y, sigmaX, sigmaY, default, default, default, beta, options);
    }
}
