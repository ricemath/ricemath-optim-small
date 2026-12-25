using System.Runtime.CompilerServices;
using System.Runtime.ExceptionServices;
using System.Runtime.InteropServices;

namespace RiceMath.OptimSmall;

/// <summary>The functions of the library, in the f64 form (double) and the f32 form (float).</summary>
public static unsafe partial class OptimSmall
{
    static OptimSmall()
    {
        Loader.Install();
    }

    /// <summary>The version of the C library.</summary>
    public static string Version()
    {
        return Marshal.PtrToStringUTF8(Native.Version()) ?? string.Empty;
    }

    private sealed class State
    {
        public State(Delegate? f, Delegate? g = null)
        {
            F = f;
            G = g;
        }

        public Delegate? F { get; }

        public Delegate? G { get; }

        public Exception? Pending { get; set; }
    }

    private static void Finish(int status, NativeDetail* d, State? st)
    {
        if (st?.Pending is { } e)
        {
            ExceptionDispatchInfo.Capture(e).Throw();
        }

        if (status != 0)
        {
            throw OptimSmallException.FromStatus(status, d);
        }
    }

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    private static double Up1(double x, nint ctx)
    {
        var s = (State)GCHandle.FromIntPtr(ctx).Target!;
        if (s.Pending is not null)
        {
            return double.NaN;
        }

        try
        {
            return ((Fn1)s.F!)(x);
        }
        catch (Exception e)
        {
            s.Pending = e;
            return double.NaN;
        }
    }

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    private static double UpN(double* x, nuint n, nint ctx)
    {
        var s = (State)GCHandle.FromIntPtr(ctx).Target!;
        if (s.Pending is not null)
        {
            return double.NaN;
        }

        try
        {
            return ((FnN)s.F!)(new ReadOnlySpan<double>(x, (int)n));
        }
        catch (Exception e)
        {
            s.Pending = e;
            return double.NaN;
        }
    }

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    private static double UpGrad(double* x, nuint n, double* g, nint ctx)
    {
        var s = (State)GCHandle.FromIntPtr(ctx).Target!;
        if (s.Pending is not null)
        {
            return double.NaN;
        }

        try
        {
            return ((FnGrad)s.F!)(new ReadOnlySpan<double>(x, (int)n), new Span<double>(g, (int)n));
        }
        catch (Exception e)
        {
            s.Pending = e;
            return double.NaN;
        }
    }

    private static void Vec(bool jacobian, double* x, nuint n, double* o, nuint ol, nint ctx)
    {
        var s = (State)GCHandle.FromIntPtr(ctx).Target!;
        var output = new Span<double>(o, (int)ol);
        if (s.Pending is null)
        {
            try
            {
                ((FnVec)(jacobian ? s.G! : s.F!))(new ReadOnlySpan<double>(x, (int)n), output);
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
    private static void UpVec(double* x, nuint n, double* o, nuint ol, nint ctx) => Vec(false, x, n, o, ol, ctx);

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    private static void UpJac(double* x, nuint n, double* o, nuint ol, nint ctx) => Vec(true, x, n, o, ol, ctx);

    private static double* Nz(double* p, double* dummy) => p == null ? dummy : p;

    /// <summary>Minimizes by golden-section search.</summary>
    public static Scalar Golden(Fn1 f, double a, double b, Options options)
    {
        var st = new State(f);
        var h = GCHandle.Alloc(st);
        Scalar r = default;
        NativeDetail d = default;
        try
        {
            int s = Native.Golden((delegate* unmanaged[Cdecl]<double, nint, double>)&Up1, GCHandle.ToIntPtr(h), a, b, &options, &r, &d);
            Finish(s, &d, st);
        }
        finally
        {
            h.Free();
        }
        return r;
    }

    /// <summary>Minimizes by Brent's method.</summary>
    public static Scalar BrentMin(Fn1 f, double a, double b, Options options)
    {
        var st = new State(f);
        var h = GCHandle.Alloc(st);
        Scalar r = default;
        NativeDetail d = default;
        try
        {
            int s = Native.BrentMin((delegate* unmanaged[Cdecl]<double, nint, double>)&Up1, GCHandle.ToIntPtr(h), a, b, &options, &r, &d);
            Finish(s, &d, st);
        }
        finally
        {
            h.Free();
        }
        return r;
    }

    /// <summary>Finds a downhill bracket.</summary>
    public static Bracket BracketMin(Fn1 f, double a, double b, Options options)
    {
        var st = new State(f);
        var h = GCHandle.Alloc(st);
        Bracket r = default;
        NativeDetail d = default;
        try
        {
            int s = Native.BracketMin((delegate* unmanaged[Cdecl]<double, nint, double>)&Up1, GCHandle.ToIntPtr(h), a, b, &options, &r, &d);
            Finish(s, &d, st);
        }
        finally
        {
            h.Free();
        }
        return r;
    }

    /// <summary>Returns the default options.</summary>
    public static Options OptionsDefault()
    {
        State? st = null;
        Options r = default;
        NativeDetail d = default;
        int s = Native.OptionsDefault(&r, &d);
        Finish(s, &d, st);
        return r;
    }

    /// <summary>Computes the Cholesky factor of the n by n matrix in place.</summary>
    public static void CholeskyFactor(Span<double> a, int n)
    {
        State? st = null;
        NativeDetail d = default;
        double dd = default;
        fixed (double* pa_ = a)
        {
            var pa = Nz(pa_, &dd);
            int s = Native.CholeskyFactor(pa, (nuint)a.Length, (nuint)n, &d);
            Finish(s, &d, st);
        }
    }

    /// <summary>Solves with the Cholesky factor; b holds the answer.</summary>
    public static void CholeskySolve(ReadOnlySpan<double> l, int n, Span<double> b)
    {
        State? st = null;
        NativeDetail d = default;
        double dd = default;
        fixed (double* pl_ = l, pb_ = b)
        {
            var pl = Nz(pl_, &dd);
            var pb = Nz(pb_, &dd);
            int s = Native.CholeskySolve(pl, (nuint)l.Length, (nuint)n, pb, (nuint)b.Length, &d);
            Finish(s, &d, st);
        }
    }

    /// <summary>Returns the log of the determinant from the Cholesky factor.</summary>
    public static double CholeskyLogdet(ReadOnlySpan<double> l, int n)
    {
        State? st = null;
        double r = default;
        NativeDetail d = default;
        double dd = default;
        fixed (double* pl_ = l)
        {
            var pl = Nz(pl_, &dd);
            int s = Native.CholeskyLogdet(pl, (nuint)l.Length, (nuint)n, &r, &d);
            Finish(s, &d, st);
        }
        return r;
    }

    /// <summary>Returns the inverse from the Cholesky factor, n by n, row by row.</summary>
    public static double[] CholeskyInverse(ReadOnlySpan<double> l, int n)
    {
        State? st = null;
        var o = new double[Math.Max(0, n) * Math.Max(0, n)];
        NativeDetail d = default;
        double dd = default;
        fixed (double* pl_ = l, po_ = o)
        {
            var pl = Nz(pl_, &dd);
            var po = Nz(po_, &dd);
            int s = Native.CholeskyInverse(pl, (nuint)l.Length, (nuint)n, po, (nuint)o.Length, &d);
            Finish(s, &d, st);
        }
        return o;
    }

    /// <summary>Updates the Cholesky factor in place for the rank-one change by v.</summary>
    public static void CholeskyRank1Update(Span<double> l, int n, Span<double> v)
    {
        State? st = null;
        NativeDetail d = default;
        double dd = default;
        fixed (double* pl_ = l, pv_ = v)
        {
            var pl = Nz(pl_, &dd);
            var pv = Nz(pv_, &dd);
            int s = Native.CholeskyRank1Update(pl, (nuint)l.Length, (nuint)n, pv, (nuint)v.Length, &d);
            Finish(s, &d, st);
        }
    }

    /// <summary>Returns the covariance scaled by the cost, n by n.</summary>
    public static double[] Covariance(ReadOnlySpan<double> jac, int m, int n, double cost)
    {
        State? st = null;
        var cov = new double[Math.Max(0, n) * Math.Max(0, n)];
        var work = new double[cov.Length + Math.Max(0, n)];
        NativeDetail d = default;
        double dd = default;
        fixed (double* pj_ = jac, pc_ = cov, pw_ = work)
        {
            var pj = Nz(pj_, &dd);
            var pc = Nz(pc_, &dd);
            var pw = Nz(pw_, &dd);
            int s = Native.Covariance(pj, (nuint)jac.Length, (nuint)m, (nuint)n, cost, pc, (nuint)cov.Length, pw, (nuint)work.Length, &d);
            Finish(s, &d, st);
        }
        return cov;
    }

    /// <summary>Returns the covariance without the cost, n by n.</summary>
    public static double[] CovarianceUnscaled(ReadOnlySpan<double> jac, int m, int n)
    {
        State? st = null;
        var cov = new double[Math.Max(0, n) * Math.Max(0, n)];
        var work = new double[cov.Length + Math.Max(0, n)];
        NativeDetail d = default;
        double dd = default;
        fixed (double* pj_ = jac, pc_ = cov, pw_ = work)
        {
            var pj = Nz(pj_, &dd);
            var pc = Nz(pc_, &dd);
            var pw = Nz(pw_, &dd);
            int s = Native.CovarianceUnscaled(pj, (nuint)jac.Length, (nuint)m, (nuint)n, pc, (nuint)cov.Length, pw, (nuint)work.Length, &d);
            Finish(s, &d, st);
        }
        return cov;
    }

    /// <summary>Returns the standard errors from the covariance matrix.</summary>
    public static double[] StandardErrors(ReadOnlySpan<double> cov, int n)
    {
        State? st = null;
        var o = new double[Math.Max(0, n)];
        NativeDetail d = default;
        double dd = default;
        fixed (double* pc_ = cov, po_ = o)
        {
            var pc = Nz(pc_, &dd);
            var po = Nz(po_, &dd);
            int s = Native.StandardErrors(pc, (nuint)cov.Length, (nuint)n, po, (nuint)o.Length, &d);
            Finish(s, &d, st);
        }
        return o;
    }

    /// <summary>Returns the correlation matrix from the covariance matrix, n by n.</summary>
    public static double[] Correlation(ReadOnlySpan<double> cov, int n)
    {
        State? st = null;
        var o = new double[Math.Max(0, n) * Math.Max(0, n)];
        NativeDetail d = default;
        double dd = default;
        fixed (double* pc_ = cov, po_ = o)
        {
            var pc = Nz(pc_, &dd);
            var po = Nz(po_, &dd);
            int s = Native.Correlation(pc, (nuint)cov.Length, (nuint)n, po, (nuint)o.Length, &d);
            Finish(s, &d, st);
        }
        return o;
    }

    /// <summary>Estimates the gradient by finite differences. The library may change x and restores it.</summary>
    public static Evaluated<double> GradientFd(FnN f, Span<double> x)
    {
        var st = new State(f);
        var h = GCHandle.Alloc(st);
        var g = new double[x.Length];
        uint ev = 0;
        NativeDetail d = default;
        double dd = default;
        try
        {
            fixed (double* px_ = x, pg_ = g)
            {
                var px = Nz(px_, &dd);
                var pg = Nz(pg_, &dd);
                int s = Native.GradientFd((delegate* unmanaged[Cdecl]<double*, nuint, nint, double>)&UpN, GCHandle.ToIntPtr(h), px, (nuint)x.Length, pg, (nuint)g.Length, &ev, &d);
                Finish(s, &d, st);
            }
        }
        finally
        {
            h.Free();
        }
        return new Evaluated<double>(g, (int)ev);
    }

    /// <summary>Estimates the gradient by Richardson extrapolation. The library may change x and restores it.</summary>
    public static Evaluated<double> GradientRichardson(FnN f, Span<double> x)
    {
        var st = new State(f);
        var h = GCHandle.Alloc(st);
        var g = new double[x.Length];
        uint ev = 0;
        NativeDetail d = default;
        double dd = default;
        try
        {
            fixed (double* px_ = x, pg_ = g)
            {
                var px = Nz(px_, &dd);
                var pg = Nz(pg_, &dd);
                int s = Native.GradientRichardson((delegate* unmanaged[Cdecl]<double*, nuint, nint, double>)&UpN, GCHandle.ToIntPtr(h), px, (nuint)x.Length, pg, (nuint)g.Length, &ev, &d);
                Finish(s, &d, st);
            }
        }
        finally
        {
            h.Free();
        }
        return new Evaluated<double>(g, (int)ev);
    }

    /// <summary>Estimates the Hessian, n by n, row by row.</summary>
    public static Evaluated<double> HessianFd(FnN f, Span<double> x)
    {
        var st = new State(f);
        var h = GCHandle.Alloc(st);
        var hs = new double[x.Length * x.Length];
        uint ev = 0;
        NativeDetail d = default;
        double dd = default;
        try
        {
            fixed (double* px_ = x, ph_ = hs)
            {
                var px = Nz(px_, &dd);
                var ph = Nz(ph_, &dd);
                int s = Native.HessianFd((delegate* unmanaged[Cdecl]<double*, nuint, nint, double>)&UpN, GCHandle.ToIntPtr(h), px, (nuint)x.Length, ph, (nuint)hs.Length, &ev, &d);
                Finish(s, &d, st);
            }
        }
        finally
        {
            h.Free();
        }
        return new Evaluated<double>(hs, (int)ev);
    }

    /// <summary>Estimates the derivative of a function of one variable by Richardson extrapolation.</summary>
    public static Derivative<double> DerivativeRichardson(Fn1 f, double x)
    {
        var st = new State(f);
        var h = GCHandle.Alloc(st);
        double r = default;
        uint ev = 0;
        NativeDetail d = default;
        try
        {
            int s = Native.DerivativeRichardson((delegate* unmanaged[Cdecl]<double, nint, double>)&Up1, GCHandle.ToIntPtr(h), x, &r, &ev, &d);
            Finish(s, &d, st);
        }
        finally
        {
            h.Free();
        }
        return new Derivative<double>(r, (int)ev);
    }

    /// <summary>Estimates the Jacobian, m by n, row by row; r0 holds the residuals at x.</summary>
    public static Evaluated<double> JacobianFd(FnVec f, Span<double> x, ReadOnlySpan<double> r0)
    {
        var st = new State(f);
        var h = GCHandle.Alloc(st);
        var jac = new double[r0.Length * x.Length];
        var work = new double[r0.Length];
        uint ev = 0;
        NativeDetail d = default;
        double dd = default;
        try
        {
            fixed (double* px_ = x, pr_ = r0, pj_ = jac, pw_ = work)
            {
                var px = Nz(px_, &dd);
                var pr = Nz(pr_, &dd);
                var pj = Nz(pj_, &dd);
                var pw = Nz(pw_, &dd);
                int s = Native.JacobianFd((delegate* unmanaged[Cdecl]<double*, nuint, double*, nuint, nint, void>)&UpVec, GCHandle.ToIntPtr(h), px, (nuint)x.Length, pr, (nuint)r0.Length, pj, (nuint)jac.Length, pw, (nuint)work.Length, &ev, &d);
                Finish(s, &d, st);
            }
        }
        finally
        {
            h.Free();
        }
        return new Evaluated<double>(jac, (int)ev);
    }

    /// <summary>Minimizes a function of several variables; x holds the best point after the call.</summary>
    public static Minimum NelderMead(FnN f, Span<double> x, Options options)
    {
        var st = new State(f);
        var h = GCHandle.Alloc(st);
        var work = new double[(int)Native.NelderMeadWorkLen((nuint)x.Length)];
        Minimum r = default;
        NativeDetail d = default;
        double dd = default;
        try
        {
            fixed (double* px_ = x, pw_ = work)
            {
                var px = Nz(px_, &dd);
                var pw = Nz(pw_, &dd);
                int s = Native.NelderMead((delegate* unmanaged[Cdecl]<double*, nuint, nint, double>)&UpN, GCHandle.ToIntPtr(h), px, (nuint)x.Length, &options, pw, (nuint)work.Length, &r, &d);
                Finish(s, &d, st);
            }
        }
        finally
        {
            h.Free();
        }
        return r;
    }

    /// <summary>Minimizes a function of several variables; x holds the best point after the call.</summary>
    public static Minimum Powell(FnN f, Span<double> x, Options options)
    {
        var st = new State(f);
        var h = GCHandle.Alloc(st);
        var work = new double[(int)Native.PowellWorkLen((nuint)x.Length)];
        Minimum r = default;
        NativeDetail d = default;
        double dd = default;
        try
        {
            fixed (double* px_ = x, pw_ = work)
            {
                var px = Nz(px_, &dd);
                var pw = Nz(pw_, &dd);
                int s = Native.Powell((delegate* unmanaged[Cdecl]<double*, nuint, nint, double>)&UpN, GCHandle.ToIntPtr(h), px, (nuint)x.Length, &options, pw, (nuint)work.Length, &r, &d);
                Finish(s, &d, st);
            }
        }
        finally
        {
            h.Free();
        }
        return r;
    }

    /// <summary>Minimizes a smooth function by BFGS with a gradient callback; x holds the best point after the call.</summary>
    public static Minimum Bfgs(FnGrad f, Span<double> x, Options options)
    {
        var st = new State(f);
        var h = GCHandle.Alloc(st);
        var work = new double[(int)Native.BfgsWorkLen((nuint)x.Length)];
        Minimum r = default;
        NativeDetail d = default;
        double dd = default;
        try
        {
            fixed (double* px_ = x, pw_ = work)
            {
                var px = Nz(px_, &dd);
                var pw = Nz(pw_, &dd);
                int s = Native.Bfgs((delegate* unmanaged[Cdecl]<double*, nuint, double*, nint, double>)&UpGrad, GCHandle.ToIntPtr(h), px, (nuint)x.Length, &options, pw, (nuint)work.Length, &r, &d);
                Finish(s, &d, st);
            }
        }
        finally
        {
            h.Free();
        }
        return r;
    }

    /// <summary>Minimizes a smooth function by BFGS with finite-difference gradients; x holds the best point after the call.</summary>
    public static Minimum BfgsFd(FnN f, Span<double> x, Options options)
    {
        var st = new State(f);
        var h = GCHandle.Alloc(st);
        var work = new double[(int)Native.BfgsFdWorkLen((nuint)x.Length)];
        Minimum r = default;
        NativeDetail d = default;
        double dd = default;
        try
        {
            fixed (double* px_ = x, pw_ = work)
            {
                var px = Nz(px_, &dd);
                var pw = Nz(pw_, &dd);
                int s = Native.BfgsFd((delegate* unmanaged[Cdecl]<double*, nuint, nint, double>)&UpN, GCHandle.ToIntPtr(h), px, (nuint)x.Length, &options, pw, (nuint)work.Length, &r, &d);
                Finish(s, &d, st);
            }
        }
        finally
        {
            h.Free();
        }
        return r;
    }

    /// <summary>Minimizes a smooth function by L-BFGS with a gradient callback and a history count; x holds the best point after the call.</summary>
    public static Minimum Lbfgs(FnGrad f, Span<double> x, int history, Options options)
    {
        var st = new State(f);
        var h = GCHandle.Alloc(st);
        var work = new double[(int)Native.LbfgsWorkLen((nuint)x.Length, (nuint)history)];
        Minimum r = default;
        NativeDetail d = default;
        double dd = default;
        try
        {
            fixed (double* px_ = x, pw_ = work)
            {
                var px = Nz(px_, &dd);
                var pw = Nz(pw_, &dd);
                int s = Native.Lbfgs((delegate* unmanaged[Cdecl]<double*, nuint, double*, nint, double>)&UpGrad, GCHandle.ToIntPtr(h), px, (nuint)x.Length, (nuint)history, &options, pw, (nuint)work.Length, &r, &d);
                Finish(s, &d, st);
            }
        }
        finally
        {
            h.Free();
        }
        return r;
    }

    /// <summary>Minimizes a function of several variables; x holds the best point after the call.</summary>
    public static Minimum NelderMeadBounded(FnN f, Span<double> x, ReadOnlySpan<double> lower, ReadOnlySpan<double> upper, Options options)
    {
        var st = new State(f);
        var h = GCHandle.Alloc(st);
        var work = new double[(int)Native.NelderMeadWorkLen((nuint)x.Length)];
        Minimum r = default;
        NativeDetail d = default;
        double dd = default;
        try
        {
            fixed (double* px_ = x, pw_ = work, pl_ = lower, pu_ = upper)
            {
                var px = Nz(px_, &dd);
                var pw = Nz(pw_, &dd);
                var pl = Nz(pl_, &dd);
                var pu = Nz(pu_, &dd);
                int s = Native.NelderMeadBounded((delegate* unmanaged[Cdecl]<double*, nuint, nint, double>)&UpN, GCHandle.ToIntPtr(h), px, (nuint)x.Length, pl, (nuint)lower.Length, pu, (nuint)upper.Length, &options, pw, (nuint)work.Length, &r, &d);
                Finish(s, &d, st);
            }
        }
        finally
        {
            h.Free();
        }
        return r;
    }

    /// <summary>Minimizes a function of several variables; x holds the best point after the call.</summary>
    public static Minimum PowellBounded(FnN f, Span<double> x, ReadOnlySpan<double> lower, ReadOnlySpan<double> upper, Options options)
    {
        var st = new State(f);
        var h = GCHandle.Alloc(st);
        var work = new double[(int)Native.PowellWorkLen((nuint)x.Length)];
        Minimum r = default;
        NativeDetail d = default;
        double dd = default;
        try
        {
            fixed (double* px_ = x, pw_ = work, pl_ = lower, pu_ = upper)
            {
                var px = Nz(px_, &dd);
                var pw = Nz(pw_, &dd);
                var pl = Nz(pl_, &dd);
                var pu = Nz(pu_, &dd);
                int s = Native.PowellBounded((delegate* unmanaged[Cdecl]<double*, nuint, nint, double>)&UpN, GCHandle.ToIntPtr(h), px, (nuint)x.Length, pl, (nuint)lower.Length, pu, (nuint)upper.Length, &options, pw, (nuint)work.Length, &r, &d);
                Finish(s, &d, st);
            }
        }
        finally
        {
            h.Free();
        }
        return r;
    }

    /// <summary>Fits a curve by Levenberg-Marquardt, with a Jacobian. x holds the best point after the call; m is the number of residuals.</summary>
    public static Minimum LevenbergMarquardt(FnVec residual, FnVec jacobian, Span<double> x, int m, Options options)
    {
        var st = new State(residual, jacobian);
        var h = GCHandle.Alloc(st);
        var work = new double[(int)Native.LmWorkLen((nuint)m, (nuint)x.Length)];
        Minimum r = default;
        NativeDetail d = default;
        double dd = default;
        try
        {
            fixed (double* px_ = x, pw_ = work)
            {
                var px = Nz(px_, &dd);
                var pw = Nz(pw_, &dd);
                int s = Native.LevenbergMarquardt((delegate* unmanaged[Cdecl]<double*, nuint, double*, nuint, nint, void>)&UpVec, (delegate* unmanaged[Cdecl]<double*, nuint, double*, nuint, nint, void>)&UpJac, GCHandle.ToIntPtr(h), px, (nuint)x.Length, (nuint)m, &options, pw, (nuint)work.Length, &r, &d);
                Finish(s, &d, st);
            }
        }
        finally
        {
            h.Free();
        }
        return r;
    }

    /// <summary>Fits a curve by Levenberg-Marquardt, with a Jacobian by finite differences. x holds the best point after the call; m is the number of residuals.</summary>
    public static Minimum LevenbergMarquardtFd(FnVec residual, Span<double> x, int m, Options options)
    {
        var st = new State(residual);
        var h = GCHandle.Alloc(st);
        var work = new double[(int)Native.LmWorkLen((nuint)m, (nuint)x.Length)];
        Minimum r = default;
        NativeDetail d = default;
        double dd = default;
        try
        {
            fixed (double* px_ = x, pw_ = work)
            {
                var px = Nz(px_, &dd);
                var pw = Nz(pw_, &dd);
                int s = Native.LevenbergMarquardtFd((delegate* unmanaged[Cdecl]<double*, nuint, double*, nuint, nint, void>)&UpVec, GCHandle.ToIntPtr(h), px, (nuint)x.Length, (nuint)m, &options, pw, (nuint)work.Length, &r, &d);
                Finish(s, &d, st);
            }
        }
        finally
        {
            h.Free();
        }
        return r;
    }

    /// <summary>Fits a curve by Levenberg-Marquardt, with weights. x holds the best point after the call; m is the number of residuals.</summary>
    public static Minimum LevenbergMarquardtWeighted(FnVec residual, FnVec jacobian, ReadOnlySpan<double> weights, Span<double> x, int m, Options options)
    {
        var st = new State(residual, jacobian);
        var h = GCHandle.Alloc(st);
        var work = new double[(int)Native.LmWorkLen((nuint)m, (nuint)x.Length)];
        Minimum r = default;
        NativeDetail d = default;
        double dd = default;
        try
        {
            fixed (double* px_ = x, pw_ = work, pq_ = weights)
            {
                var px = Nz(px_, &dd);
                var pw = Nz(pw_, &dd);
                var pq = Nz(pq_, &dd);
                int s = Native.LevenbergMarquardtWeighted((delegate* unmanaged[Cdecl]<double*, nuint, double*, nuint, nint, void>)&UpVec, (delegate* unmanaged[Cdecl]<double*, nuint, double*, nuint, nint, void>)&UpJac, GCHandle.ToIntPtr(h), pq, (nuint)weights.Length, px, (nuint)x.Length, (nuint)m, &options, pw, (nuint)work.Length, &r, &d);
                Finish(s, &d, st);
            }
        }
        finally
        {
            h.Free();
        }
        return r;
    }

    /// <summary>Fits a curve by Levenberg-Marquardt, with a robust loss: 0 linear, 1 soft L1, 2 Huber, 3 Cauchy. x holds the best point after the call; m is the number of residuals.</summary>
    public static Minimum LevenbergMarquardtRobust(FnVec residual, FnVec jacobian, uint loss, double fScale, Span<double> x, int m, Options options)
    {
        var st = new State(residual, jacobian);
        var h = GCHandle.Alloc(st);
        var work = new double[(int)Native.LmRobustWorkLen((nuint)m, (nuint)x.Length)];
        Minimum r = default;
        NativeDetail d = default;
        double dd = default;
        try
        {
            fixed (double* px_ = x, pw_ = work)
            {
                var px = Nz(px_, &dd);
                var pw = Nz(pw_, &dd);
                int s = Native.LevenbergMarquardtRobust((delegate* unmanaged[Cdecl]<double*, nuint, double*, nuint, nint, void>)&UpVec, (delegate* unmanaged[Cdecl]<double*, nuint, double*, nuint, nint, void>)&UpJac, GCHandle.ToIntPtr(h), loss, fScale, px, (nuint)x.Length, (nuint)m, &options, pw, (nuint)work.Length, &r, &d);
                Finish(s, &d, st);
            }
        }
        finally
        {
            h.Free();
        }
        return r;
    }

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    private static float Up1F32(float x, nint ctx)
    {
        var s = (State)GCHandle.FromIntPtr(ctx).Target!;
        if (s.Pending is not null)
        {
            return float.NaN;
        }

        try
        {
            return ((Fn1F32)s.F!)(x);
        }
        catch (Exception e)
        {
            s.Pending = e;
            return float.NaN;
        }
    }

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    private static float UpNF32(float* x, nuint n, nint ctx)
    {
        var s = (State)GCHandle.FromIntPtr(ctx).Target!;
        if (s.Pending is not null)
        {
            return float.NaN;
        }

        try
        {
            return ((FnNF32)s.F!)(new ReadOnlySpan<float>(x, (int)n));
        }
        catch (Exception e)
        {
            s.Pending = e;
            return float.NaN;
        }
    }

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    private static float UpGradF32(float* x, nuint n, float* g, nint ctx)
    {
        var s = (State)GCHandle.FromIntPtr(ctx).Target!;
        if (s.Pending is not null)
        {
            return float.NaN;
        }

        try
        {
            return ((FnGradF32)s.F!)(new ReadOnlySpan<float>(x, (int)n), new Span<float>(g, (int)n));
        }
        catch (Exception e)
        {
            s.Pending = e;
            return float.NaN;
        }
    }

    private static void VecF32(bool jacobian, float* x, nuint n, float* o, nuint ol, nint ctx)
    {
        var s = (State)GCHandle.FromIntPtr(ctx).Target!;
        var output = new Span<float>(o, (int)ol);
        if (s.Pending is null)
        {
            try
            {
                ((FnVecF32)(jacobian ? s.G! : s.F!))(new ReadOnlySpan<float>(x, (int)n), output);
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
    private static void UpVecF32(float* x, nuint n, float* o, nuint ol, nint ctx) => VecF32(false, x, n, o, ol, ctx);

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    private static void UpJacF32(float* x, nuint n, float* o, nuint ol, nint ctx) => VecF32(true, x, n, o, ol, ctx);

    /// <summary>Solves least squares with every unknown at least 0. The matrix a is row-major, m by n.</summary>
    public static NnlsResult Nnls(ReadOnlySpan<double> a, int m, int n, ReadOnlySpan<double> b)
    {
        State? st = null;
        var x = new double[Math.Max(0, n)];
        var work = new double[n is < 1 or > 64 ? 0 : (int)Native.NnlsWorkLen((nuint)(Math.Max(0, m)), (nuint)n)];
        NativeDetail d = default;
        double dd = default;
        double r = default;
        uint it = default;
        nuint free = default;
        fixed (double* pa_ = a, pb_ = b, px_ = x, pw_ = work)
        {
            var pa = Nz(pa_, &dd);
            var pb = Nz(pb_, &dd);
            var px = Nz(px_, &dd);
            var pw = Nz(pw_, &dd);
            int s = Native.Nnls(pa, (nuint)a.Length, (nuint)m, (nuint)n, pb, (nuint)b.Length, px, (nuint)x.Length, pw, (nuint)work.Length, &r, &it, &free, &d);
            Finish(s, &d, st);
        }
        return new NnlsResult(x, r, it, (int)free);
    }

    /// <summary>Solves non-negative least squares with the error sigma of each row. The matrix a is row-major, m by n.</summary>
    public static NnlsResult NnlsWeighted(ReadOnlySpan<double> a, int m, int n, ReadOnlySpan<double> b, ReadOnlySpan<double> sigma)
    {
        State? st = null;
        var x = new double[Math.Max(0, n)];
        var work = new double[n is < 1 or > 64 ? 0 : (int)Native.NnlsWorkLen((nuint)(Math.Max(0, m)), (nuint)n)];
        NativeDetail d = default;
        double dd = default;
        double r = default;
        uint it = default;
        nuint free = default;
        fixed (double* pa_ = a, pb_ = b, psigma_ = sigma, px_ = x, pw_ = work)
        {
            var pa = Nz(pa_, &dd);
            var pb = Nz(pb_, &dd);
            var psigma = Nz(psigma_, &dd);
            var px = Nz(px_, &dd);
            var pw = Nz(pw_, &dd);
            int s = Native.NnlsWeighted(pa, (nuint)a.Length, (nuint)m, (nuint)n, pb, (nuint)b.Length, psigma, (nuint)sigma.Length, px, (nuint)x.Length, pw, (nuint)work.Length, &r, &it, &free, &d);
            Finish(s, &d, st);
        }
        return new NnlsResult(x, r, it, (int)free);
    }

    /// <summary>Solves least squares with a lower and an upper bound on each unknown. The matrix a is row-major, m by n.</summary>
    public static NnlsResult BoundedLeastSquares(ReadOnlySpan<double> a, int m, int n, ReadOnlySpan<double> b, ReadOnlySpan<double> lower, ReadOnlySpan<double> upper)
    {
        State? st = null;
        var x = new double[Math.Max(0, n)];
        var work = new double[n is < 1 or > 64 ? 0 : (int)Native.NnlsWorkLen((nuint)(Math.Max(0, m)), (nuint)n)];
        NativeDetail d = default;
        double dd = default;
        double r = default;
        uint it = default;
        nuint free = default;
        fixed (double* pa_ = a, pb_ = b, plower_ = lower, pupper_ = upper, px_ = x, pw_ = work)
        {
            var pa = Nz(pa_, &dd);
            var pb = Nz(pb_, &dd);
            var plower = Nz(plower_, &dd);
            var pupper = Nz(pupper_, &dd);
            var px = Nz(px_, &dd);
            var pw = Nz(pw_, &dd);
            int s = Native.BoundedLeastSquares(pa, (nuint)a.Length, (nuint)m, (nuint)n, pb, (nuint)b.Length, plower, (nuint)lower.Length, pupper, (nuint)upper.Length, px, (nuint)x.Length, pw, (nuint)work.Length, &r, &it, &free, &d);
            Finish(s, &d, st);
        }
        return new NnlsResult(x, r, it, (int)free);
    }

    /// <summary>Solves non-negative least squares with the sum of the unknowns held at total. The matrix a is row-major, m by n.</summary>
    public static NnlsResult NnlsWithSumConstraint(ReadOnlySpan<double> a, int m, int n, ReadOnlySpan<double> b, double total)
    {
        State? st = null;
        var x = new double[Math.Max(0, n)];
        var work = new double[n is < 1 or > 64 ? 0 : (int)Native.NnlsWorkLen((nuint)(Math.Max(0, m) + 1), (nuint)n)];
        NativeDetail d = default;
        double dd = default;
        double r = default;
        uint it = default;
        nuint free = default;
        fixed (double* pa_ = a, pb_ = b, px_ = x, pw_ = work)
        {
            var pa = Nz(pa_, &dd);
            var pb = Nz(pb_, &dd);
            var px = Nz(px_, &dd);
            var pw = Nz(pw_, &dd);
            int s = Native.NnlsWithSumConstraint(pa, (nuint)a.Length, (nuint)m, (nuint)n, pb, (nuint)b.Length, total, px, (nuint)x.Length, pw, (nuint)work.Length, &r, &it, &free, &d);
            Finish(s, &d, st);
        }
        return new NnlsResult(x, r, it, (int)free);
    }

    /// <summary>Returns the n by n covariance of the free unknowns of an NNLS fit; unknowns at 0 give zero rows and columns.</summary>
    public static double[] NnlsCovariance(ReadOnlySpan<double> a, int m, int n, ReadOnlySpan<double> x, double residualNorm)
    {
        State? st = null;
        int size = n is < 1 or > 64 ? 0 : n * n;
        var cov = new double[size];
        var work = new double[2 * size];
        NativeDetail d = default;
        double dd = default;
        fixed (double* pa_ = a, px_ = x, pc_ = cov, pw_ = work)
        {
            var pa = Nz(pa_, &dd);
            var px = Nz(px_, &dd);
            var pc = Nz(pc_, &dd);
            var pw = Nz(pw_, &dd);
            int s = Native.NnlsCovariance(pa, (nuint)a.Length, (nuint)m, (nuint)n, px, (nuint)x.Length, residualNorm, pc, (nuint)cov.Length, pw, (nuint)work.Length, &d);
            Finish(s, &d, st);
        }
        return cov;
    }

    private static float* NzF32(float* p, float* dummy) => p == null ? dummy : p;

    /// <summary>Minimizes by golden-section search.</summary>
    public static ScalarF32 Golden(Fn1F32 f, float a, float b, OptionsF32 options)
    {
        var st = new State(f);
        var h = GCHandle.Alloc(st);
        ScalarF32 r = default;
        NativeDetail d = default;
        try
        {
            int s = Native.GoldenF32((delegate* unmanaged[Cdecl]<float, nint, float>)&Up1F32, GCHandle.ToIntPtr(h), a, b, &options, &r, &d);
            Finish(s, &d, st);
        }
        finally
        {
            h.Free();
        }
        return r;
    }

    /// <summary>Minimizes by Brent's method.</summary>
    public static ScalarF32 BrentMin(Fn1F32 f, float a, float b, OptionsF32 options)
    {
        var st = new State(f);
        var h = GCHandle.Alloc(st);
        ScalarF32 r = default;
        NativeDetail d = default;
        try
        {
            int s = Native.BrentMinF32((delegate* unmanaged[Cdecl]<float, nint, float>)&Up1F32, GCHandle.ToIntPtr(h), a, b, &options, &r, &d);
            Finish(s, &d, st);
        }
        finally
        {
            h.Free();
        }
        return r;
    }

    /// <summary>Finds a downhill bracket.</summary>
    public static BracketF32 BracketMin(Fn1F32 f, float a, float b, OptionsF32 options)
    {
        var st = new State(f);
        var h = GCHandle.Alloc(st);
        BracketF32 r = default;
        NativeDetail d = default;
        try
        {
            int s = Native.BracketMinF32((delegate* unmanaged[Cdecl]<float, nint, float>)&Up1F32, GCHandle.ToIntPtr(h), a, b, &options, &r, &d);
            Finish(s, &d, st);
        }
        finally
        {
            h.Free();
        }
        return r;
    }

    /// <summary>Returns the default options.</summary>
    public static OptionsF32 OptionsDefaultF32()
    {
        State? st = null;
        OptionsF32 r = default;
        NativeDetail d = default;
        int s = Native.OptionsDefaultF32(&r, &d);
        Finish(s, &d, st);
        return r;
    }

    /// <summary>Computes the Cholesky factor of the n by n matrix in place.</summary>
    public static void CholeskyFactor(Span<float> a, int n)
    {
        State? st = null;
        NativeDetail d = default;
        float dd = default;
        fixed (float* pa_ = a)
        {
            var pa = NzF32(pa_, &dd);
            int s = Native.CholeskyFactorF32(pa, (nuint)a.Length, (nuint)n, &d);
            Finish(s, &d, st);
        }
    }

    /// <summary>Solves with the Cholesky factor; b holds the answer.</summary>
    public static void CholeskySolve(ReadOnlySpan<float> l, int n, Span<float> b)
    {
        State? st = null;
        NativeDetail d = default;
        float dd = default;
        fixed (float* pl_ = l, pb_ = b)
        {
            var pl = NzF32(pl_, &dd);
            var pb = NzF32(pb_, &dd);
            int s = Native.CholeskySolveF32(pl, (nuint)l.Length, (nuint)n, pb, (nuint)b.Length, &d);
            Finish(s, &d, st);
        }
    }

    /// <summary>Returns the log of the determinant from the Cholesky factor.</summary>
    public static float CholeskyLogdet(ReadOnlySpan<float> l, int n)
    {
        State? st = null;
        float r = default;
        NativeDetail d = default;
        float dd = default;
        fixed (float* pl_ = l)
        {
            var pl = NzF32(pl_, &dd);
            int s = Native.CholeskyLogdetF32(pl, (nuint)l.Length, (nuint)n, &r, &d);
            Finish(s, &d, st);
        }
        return r;
    }

    /// <summary>Returns the inverse from the Cholesky factor, n by n, row by row.</summary>
    public static float[] CholeskyInverse(ReadOnlySpan<float> l, int n)
    {
        State? st = null;
        var o = new float[Math.Max(0, n) * Math.Max(0, n)];
        NativeDetail d = default;
        float dd = default;
        fixed (float* pl_ = l, po_ = o)
        {
            var pl = NzF32(pl_, &dd);
            var po = NzF32(po_, &dd);
            int s = Native.CholeskyInverseF32(pl, (nuint)l.Length, (nuint)n, po, (nuint)o.Length, &d);
            Finish(s, &d, st);
        }
        return o;
    }

    /// <summary>Updates the Cholesky factor in place for the rank-one change by v.</summary>
    public static void CholeskyRank1Update(Span<float> l, int n, Span<float> v)
    {
        State? st = null;
        NativeDetail d = default;
        float dd = default;
        fixed (float* pl_ = l, pv_ = v)
        {
            var pl = NzF32(pl_, &dd);
            var pv = NzF32(pv_, &dd);
            int s = Native.CholeskyRank1UpdateF32(pl, (nuint)l.Length, (nuint)n, pv, (nuint)v.Length, &d);
            Finish(s, &d, st);
        }
    }

    /// <summary>Returns the covariance scaled by the cost, n by n.</summary>
    public static float[] Covariance(ReadOnlySpan<float> jac, int m, int n, float cost)
    {
        State? st = null;
        var cov = new float[Math.Max(0, n) * Math.Max(0, n)];
        var work = new float[cov.Length + Math.Max(0, n)];
        NativeDetail d = default;
        float dd = default;
        fixed (float* pj_ = jac, pc_ = cov, pw_ = work)
        {
            var pj = NzF32(pj_, &dd);
            var pc = NzF32(pc_, &dd);
            var pw = NzF32(pw_, &dd);
            int s = Native.CovarianceF32(pj, (nuint)jac.Length, (nuint)m, (nuint)n, cost, pc, (nuint)cov.Length, pw, (nuint)work.Length, &d);
            Finish(s, &d, st);
        }
        return cov;
    }

    /// <summary>Returns the covariance without the cost, n by n.</summary>
    public static float[] CovarianceUnscaled(ReadOnlySpan<float> jac, int m, int n)
    {
        State? st = null;
        var cov = new float[Math.Max(0, n) * Math.Max(0, n)];
        var work = new float[cov.Length + Math.Max(0, n)];
        NativeDetail d = default;
        float dd = default;
        fixed (float* pj_ = jac, pc_ = cov, pw_ = work)
        {
            var pj = NzF32(pj_, &dd);
            var pc = NzF32(pc_, &dd);
            var pw = NzF32(pw_, &dd);
            int s = Native.CovarianceUnscaledF32(pj, (nuint)jac.Length, (nuint)m, (nuint)n, pc, (nuint)cov.Length, pw, (nuint)work.Length, &d);
            Finish(s, &d, st);
        }
        return cov;
    }

    /// <summary>Returns the standard errors from the covariance matrix.</summary>
    public static float[] StandardErrors(ReadOnlySpan<float> cov, int n)
    {
        State? st = null;
        var o = new float[Math.Max(0, n)];
        NativeDetail d = default;
        float dd = default;
        fixed (float* pc_ = cov, po_ = o)
        {
            var pc = NzF32(pc_, &dd);
            var po = NzF32(po_, &dd);
            int s = Native.StandardErrorsF32(pc, (nuint)cov.Length, (nuint)n, po, (nuint)o.Length, &d);
            Finish(s, &d, st);
        }
        return o;
    }

    /// <summary>Returns the correlation matrix from the covariance matrix, n by n.</summary>
    public static float[] Correlation(ReadOnlySpan<float> cov, int n)
    {
        State? st = null;
        var o = new float[Math.Max(0, n) * Math.Max(0, n)];
        NativeDetail d = default;
        float dd = default;
        fixed (float* pc_ = cov, po_ = o)
        {
            var pc = NzF32(pc_, &dd);
            var po = NzF32(po_, &dd);
            int s = Native.CorrelationF32(pc, (nuint)cov.Length, (nuint)n, po, (nuint)o.Length, &d);
            Finish(s, &d, st);
        }
        return o;
    }

    /// <summary>Estimates the gradient by finite differences. The library may change x and restores it.</summary>
    public static Evaluated<float> GradientFd(FnNF32 f, Span<float> x)
    {
        var st = new State(f);
        var h = GCHandle.Alloc(st);
        var g = new float[x.Length];
        uint ev = 0;
        NativeDetail d = default;
        float dd = default;
        try
        {
            fixed (float* px_ = x, pg_ = g)
            {
                var px = NzF32(px_, &dd);
                var pg = NzF32(pg_, &dd);
                int s = Native.GradientFdF32((delegate* unmanaged[Cdecl]<float*, nuint, nint, float>)&UpNF32, GCHandle.ToIntPtr(h), px, (nuint)x.Length, pg, (nuint)g.Length, &ev, &d);
                Finish(s, &d, st);
            }
        }
        finally
        {
            h.Free();
        }
        return new Evaluated<float>(g, (int)ev);
    }

    /// <summary>Estimates the gradient by Richardson extrapolation. The library may change x and restores it.</summary>
    public static Evaluated<float> GradientRichardson(FnNF32 f, Span<float> x)
    {
        var st = new State(f);
        var h = GCHandle.Alloc(st);
        var g = new float[x.Length];
        uint ev = 0;
        NativeDetail d = default;
        float dd = default;
        try
        {
            fixed (float* px_ = x, pg_ = g)
            {
                var px = NzF32(px_, &dd);
                var pg = NzF32(pg_, &dd);
                int s = Native.GradientRichardsonF32((delegate* unmanaged[Cdecl]<float*, nuint, nint, float>)&UpNF32, GCHandle.ToIntPtr(h), px, (nuint)x.Length, pg, (nuint)g.Length, &ev, &d);
                Finish(s, &d, st);
            }
        }
        finally
        {
            h.Free();
        }
        return new Evaluated<float>(g, (int)ev);
    }

    /// <summary>Estimates the Hessian, n by n, row by row.</summary>
    public static Evaluated<float> HessianFd(FnNF32 f, Span<float> x)
    {
        var st = new State(f);
        var h = GCHandle.Alloc(st);
        var hs = new float[x.Length * x.Length];
        uint ev = 0;
        NativeDetail d = default;
        float dd = default;
        try
        {
            fixed (float* px_ = x, ph_ = hs)
            {
                var px = NzF32(px_, &dd);
                var ph = NzF32(ph_, &dd);
                int s = Native.HessianFdF32((delegate* unmanaged[Cdecl]<float*, nuint, nint, float>)&UpNF32, GCHandle.ToIntPtr(h), px, (nuint)x.Length, ph, (nuint)hs.Length, &ev, &d);
                Finish(s, &d, st);
            }
        }
        finally
        {
            h.Free();
        }
        return new Evaluated<float>(hs, (int)ev);
    }

    /// <summary>Estimates the derivative of a function of one variable by Richardson extrapolation.</summary>
    public static Derivative<float> DerivativeRichardson(Fn1F32 f, float x)
    {
        var st = new State(f);
        var h = GCHandle.Alloc(st);
        float r = default;
        uint ev = 0;
        NativeDetail d = default;
        try
        {
            int s = Native.DerivativeRichardsonF32((delegate* unmanaged[Cdecl]<float, nint, float>)&Up1F32, GCHandle.ToIntPtr(h), x, &r, &ev, &d);
            Finish(s, &d, st);
        }
        finally
        {
            h.Free();
        }
        return new Derivative<float>(r, (int)ev);
    }

    /// <summary>Estimates the Jacobian, m by n, row by row; r0 holds the residuals at x.</summary>
    public static Evaluated<float> JacobianFd(FnVecF32 f, Span<float> x, ReadOnlySpan<float> r0)
    {
        var st = new State(f);
        var h = GCHandle.Alloc(st);
        var jac = new float[r0.Length * x.Length];
        var work = new float[r0.Length];
        uint ev = 0;
        NativeDetail d = default;
        float dd = default;
        try
        {
            fixed (float* px_ = x, pr_ = r0, pj_ = jac, pw_ = work)
            {
                var px = NzF32(px_, &dd);
                var pr = NzF32(pr_, &dd);
                var pj = NzF32(pj_, &dd);
                var pw = NzF32(pw_, &dd);
                int s = Native.JacobianFdF32((delegate* unmanaged[Cdecl]<float*, nuint, float*, nuint, nint, void>)&UpVecF32, GCHandle.ToIntPtr(h), px, (nuint)x.Length, pr, (nuint)r0.Length, pj, (nuint)jac.Length, pw, (nuint)work.Length, &ev, &d);
                Finish(s, &d, st);
            }
        }
        finally
        {
            h.Free();
        }
        return new Evaluated<float>(jac, (int)ev);
    }

    /// <summary>Minimizes a function of several variables; x holds the best point after the call.</summary>
    public static MinimumF32 NelderMead(FnNF32 f, Span<float> x, OptionsF32 options)
    {
        var st = new State(f);
        var h = GCHandle.Alloc(st);
        var work = new float[(int)Native.NelderMeadWorkLen((nuint)x.Length)];
        MinimumF32 r = default;
        NativeDetail d = default;
        float dd = default;
        try
        {
            fixed (float* px_ = x, pw_ = work)
            {
                var px = NzF32(px_, &dd);
                var pw = NzF32(pw_, &dd);
                int s = Native.NelderMeadF32((delegate* unmanaged[Cdecl]<float*, nuint, nint, float>)&UpNF32, GCHandle.ToIntPtr(h), px, (nuint)x.Length, &options, pw, (nuint)work.Length, &r, &d);
                Finish(s, &d, st);
            }
        }
        finally
        {
            h.Free();
        }
        return r;
    }

    /// <summary>Minimizes a function of several variables; x holds the best point after the call.</summary>
    public static MinimumF32 Powell(FnNF32 f, Span<float> x, OptionsF32 options)
    {
        var st = new State(f);
        var h = GCHandle.Alloc(st);
        var work = new float[(int)Native.PowellWorkLen((nuint)x.Length)];
        MinimumF32 r = default;
        NativeDetail d = default;
        float dd = default;
        try
        {
            fixed (float* px_ = x, pw_ = work)
            {
                var px = NzF32(px_, &dd);
                var pw = NzF32(pw_, &dd);
                int s = Native.PowellF32((delegate* unmanaged[Cdecl]<float*, nuint, nint, float>)&UpNF32, GCHandle.ToIntPtr(h), px, (nuint)x.Length, &options, pw, (nuint)work.Length, &r, &d);
                Finish(s, &d, st);
            }
        }
        finally
        {
            h.Free();
        }
        return r;
    }

    /// <summary>Minimizes a smooth function by BFGS with a gradient callback; x holds the best point after the call.</summary>
    public static MinimumF32 Bfgs(FnGradF32 f, Span<float> x, OptionsF32 options)
    {
        var st = new State(f);
        var h = GCHandle.Alloc(st);
        var work = new float[(int)Native.BfgsWorkLen((nuint)x.Length)];
        MinimumF32 r = default;
        NativeDetail d = default;
        float dd = default;
        try
        {
            fixed (float* px_ = x, pw_ = work)
            {
                var px = NzF32(px_, &dd);
                var pw = NzF32(pw_, &dd);
                int s = Native.BfgsF32((delegate* unmanaged[Cdecl]<float*, nuint, float*, nint, float>)&UpGradF32, GCHandle.ToIntPtr(h), px, (nuint)x.Length, &options, pw, (nuint)work.Length, &r, &d);
                Finish(s, &d, st);
            }
        }
        finally
        {
            h.Free();
        }
        return r;
    }

    /// <summary>Minimizes a smooth function by BFGS with finite-difference gradients; x holds the best point after the call.</summary>
    public static MinimumF32 BfgsFd(FnNF32 f, Span<float> x, OptionsF32 options)
    {
        var st = new State(f);
        var h = GCHandle.Alloc(st);
        var work = new float[(int)Native.BfgsFdWorkLen((nuint)x.Length)];
        MinimumF32 r = default;
        NativeDetail d = default;
        float dd = default;
        try
        {
            fixed (float* px_ = x, pw_ = work)
            {
                var px = NzF32(px_, &dd);
                var pw = NzF32(pw_, &dd);
                int s = Native.BfgsFdF32((delegate* unmanaged[Cdecl]<float*, nuint, nint, float>)&UpNF32, GCHandle.ToIntPtr(h), px, (nuint)x.Length, &options, pw, (nuint)work.Length, &r, &d);
                Finish(s, &d, st);
            }
        }
        finally
        {
            h.Free();
        }
        return r;
    }

    /// <summary>Minimizes a smooth function by L-BFGS with a gradient callback and a history count; x holds the best point after the call.</summary>
    public static MinimumF32 Lbfgs(FnGradF32 f, Span<float> x, int history, OptionsF32 options)
    {
        var st = new State(f);
        var h = GCHandle.Alloc(st);
        var work = new float[(int)Native.LbfgsWorkLen((nuint)x.Length, (nuint)history)];
        MinimumF32 r = default;
        NativeDetail d = default;
        float dd = default;
        try
        {
            fixed (float* px_ = x, pw_ = work)
            {
                var px = NzF32(px_, &dd);
                var pw = NzF32(pw_, &dd);
                int s = Native.LbfgsF32((delegate* unmanaged[Cdecl]<float*, nuint, float*, nint, float>)&UpGradF32, GCHandle.ToIntPtr(h), px, (nuint)x.Length, (nuint)history, &options, pw, (nuint)work.Length, &r, &d);
                Finish(s, &d, st);
            }
        }
        finally
        {
            h.Free();
        }
        return r;
    }

    /// <summary>Minimizes a function of several variables; x holds the best point after the call.</summary>
    public static MinimumF32 NelderMeadBounded(FnNF32 f, Span<float> x, ReadOnlySpan<float> lower, ReadOnlySpan<float> upper, OptionsF32 options)
    {
        var st = new State(f);
        var h = GCHandle.Alloc(st);
        var work = new float[(int)Native.NelderMeadWorkLen((nuint)x.Length)];
        MinimumF32 r = default;
        NativeDetail d = default;
        float dd = default;
        try
        {
            fixed (float* px_ = x, pw_ = work, pl_ = lower, pu_ = upper)
            {
                var px = NzF32(px_, &dd);
                var pw = NzF32(pw_, &dd);
                var pl = NzF32(pl_, &dd);
                var pu = NzF32(pu_, &dd);
                int s = Native.NelderMeadBoundedF32((delegate* unmanaged[Cdecl]<float*, nuint, nint, float>)&UpNF32, GCHandle.ToIntPtr(h), px, (nuint)x.Length, pl, (nuint)lower.Length, pu, (nuint)upper.Length, &options, pw, (nuint)work.Length, &r, &d);
                Finish(s, &d, st);
            }
        }
        finally
        {
            h.Free();
        }
        return r;
    }

    /// <summary>Minimizes a function of several variables; x holds the best point after the call.</summary>
    public static MinimumF32 PowellBounded(FnNF32 f, Span<float> x, ReadOnlySpan<float> lower, ReadOnlySpan<float> upper, OptionsF32 options)
    {
        var st = new State(f);
        var h = GCHandle.Alloc(st);
        var work = new float[(int)Native.PowellWorkLen((nuint)x.Length)];
        MinimumF32 r = default;
        NativeDetail d = default;
        float dd = default;
        try
        {
            fixed (float* px_ = x, pw_ = work, pl_ = lower, pu_ = upper)
            {
                var px = NzF32(px_, &dd);
                var pw = NzF32(pw_, &dd);
                var pl = NzF32(pl_, &dd);
                var pu = NzF32(pu_, &dd);
                int s = Native.PowellBoundedF32((delegate* unmanaged[Cdecl]<float*, nuint, nint, float>)&UpNF32, GCHandle.ToIntPtr(h), px, (nuint)x.Length, pl, (nuint)lower.Length, pu, (nuint)upper.Length, &options, pw, (nuint)work.Length, &r, &d);
                Finish(s, &d, st);
            }
        }
        finally
        {
            h.Free();
        }
        return r;
    }

    /// <summary>Fits a curve by Levenberg-Marquardt, with a Jacobian. x holds the best point after the call; m is the number of residuals.</summary>
    public static MinimumF32 LevenbergMarquardt(FnVecF32 residual, FnVecF32 jacobian, Span<float> x, int m, OptionsF32 options)
    {
        var st = new State(residual, jacobian);
        var h = GCHandle.Alloc(st);
        var work = new float[(int)Native.LmWorkLen((nuint)m, (nuint)x.Length)];
        MinimumF32 r = default;
        NativeDetail d = default;
        float dd = default;
        try
        {
            fixed (float* px_ = x, pw_ = work)
            {
                var px = NzF32(px_, &dd);
                var pw = NzF32(pw_, &dd);
                int s = Native.LevenbergMarquardtF32((delegate* unmanaged[Cdecl]<float*, nuint, float*, nuint, nint, void>)&UpVecF32, (delegate* unmanaged[Cdecl]<float*, nuint, float*, nuint, nint, void>)&UpJacF32, GCHandle.ToIntPtr(h), px, (nuint)x.Length, (nuint)m, &options, pw, (nuint)work.Length, &r, &d);
                Finish(s, &d, st);
            }
        }
        finally
        {
            h.Free();
        }
        return r;
    }

    /// <summary>Fits a curve by Levenberg-Marquardt, with a Jacobian by finite differences. x holds the best point after the call; m is the number of residuals.</summary>
    public static MinimumF32 LevenbergMarquardtFd(FnVecF32 residual, Span<float> x, int m, OptionsF32 options)
    {
        var st = new State(residual);
        var h = GCHandle.Alloc(st);
        var work = new float[(int)Native.LmWorkLen((nuint)m, (nuint)x.Length)];
        MinimumF32 r = default;
        NativeDetail d = default;
        float dd = default;
        try
        {
            fixed (float* px_ = x, pw_ = work)
            {
                var px = NzF32(px_, &dd);
                var pw = NzF32(pw_, &dd);
                int s = Native.LevenbergMarquardtFdF32((delegate* unmanaged[Cdecl]<float*, nuint, float*, nuint, nint, void>)&UpVecF32, GCHandle.ToIntPtr(h), px, (nuint)x.Length, (nuint)m, &options, pw, (nuint)work.Length, &r, &d);
                Finish(s, &d, st);
            }
        }
        finally
        {
            h.Free();
        }
        return r;
    }

    /// <summary>Fits a curve by Levenberg-Marquardt, with weights. x holds the best point after the call; m is the number of residuals.</summary>
    public static MinimumF32 LevenbergMarquardtWeighted(FnVecF32 residual, FnVecF32 jacobian, ReadOnlySpan<float> weights, Span<float> x, int m, OptionsF32 options)
    {
        var st = new State(residual, jacobian);
        var h = GCHandle.Alloc(st);
        var work = new float[(int)Native.LmWorkLen((nuint)m, (nuint)x.Length)];
        MinimumF32 r = default;
        NativeDetail d = default;
        float dd = default;
        try
        {
            fixed (float* px_ = x, pw_ = work, pq_ = weights)
            {
                var px = NzF32(px_, &dd);
                var pw = NzF32(pw_, &dd);
                var pq = NzF32(pq_, &dd);
                int s = Native.LevenbergMarquardtWeightedF32((delegate* unmanaged[Cdecl]<float*, nuint, float*, nuint, nint, void>)&UpVecF32, (delegate* unmanaged[Cdecl]<float*, nuint, float*, nuint, nint, void>)&UpJacF32, GCHandle.ToIntPtr(h), pq, (nuint)weights.Length, px, (nuint)x.Length, (nuint)m, &options, pw, (nuint)work.Length, &r, &d);
                Finish(s, &d, st);
            }
        }
        finally
        {
            h.Free();
        }
        return r;
    }

    /// <summary>Fits a curve by Levenberg-Marquardt, with a robust loss: 0 linear, 1 soft L1, 2 Huber, 3 Cauchy. x holds the best point after the call; m is the number of residuals.</summary>
    public static MinimumF32 LevenbergMarquardtRobust(FnVecF32 residual, FnVecF32 jacobian, uint loss, float fScale, Span<float> x, int m, OptionsF32 options)
    {
        var st = new State(residual, jacobian);
        var h = GCHandle.Alloc(st);
        var work = new float[(int)Native.LmRobustWorkLen((nuint)m, (nuint)x.Length)];
        MinimumF32 r = default;
        NativeDetail d = default;
        float dd = default;
        try
        {
            fixed (float* px_ = x, pw_ = work)
            {
                var px = NzF32(px_, &dd);
                var pw = NzF32(pw_, &dd);
                int s = Native.LevenbergMarquardtRobustF32((delegate* unmanaged[Cdecl]<float*, nuint, float*, nuint, nint, void>)&UpVecF32, (delegate* unmanaged[Cdecl]<float*, nuint, float*, nuint, nint, void>)&UpJacF32, GCHandle.ToIntPtr(h), loss, fScale, px, (nuint)x.Length, (nuint)m, &options, pw, (nuint)work.Length, &r, &d);
                Finish(s, &d, st);
            }
        }
        finally
        {
            h.Free();
        }
        return r;
    }

    /// <summary>Solves least squares with every unknown at least 0. The matrix a is row-major, m by n.</summary>
    public static NnlsResultF32 Nnls(ReadOnlySpan<float> a, int m, int n, ReadOnlySpan<float> b)
    {
        State? st = null;
        var x = new float[Math.Max(0, n)];
        var work = new float[n is < 1 or > 64 ? 0 : (int)Native.NnlsWorkLen((nuint)(Math.Max(0, m)), (nuint)n)];
        NativeDetail d = default;
        float dd = default;
        float r = default;
        uint it = default;
        nuint free = default;
        fixed (float* pa_ = a, pb_ = b, px_ = x, pw_ = work)
        {
            var pa = NzF32(pa_, &dd);
            var pb = NzF32(pb_, &dd);
            var px = NzF32(px_, &dd);
            var pw = NzF32(pw_, &dd);
            int s = Native.NnlsF32(pa, (nuint)a.Length, (nuint)m, (nuint)n, pb, (nuint)b.Length, px, (nuint)x.Length, pw, (nuint)work.Length, &r, &it, &free, &d);
            Finish(s, &d, st);
        }
        return new NnlsResultF32(x, r, it, (int)free);
    }

    /// <summary>Solves non-negative least squares with the error sigma of each row. The matrix a is row-major, m by n.</summary>
    public static NnlsResultF32 NnlsWeighted(ReadOnlySpan<float> a, int m, int n, ReadOnlySpan<float> b, ReadOnlySpan<float> sigma)
    {
        State? st = null;
        var x = new float[Math.Max(0, n)];
        var work = new float[n is < 1 or > 64 ? 0 : (int)Native.NnlsWorkLen((nuint)(Math.Max(0, m)), (nuint)n)];
        NativeDetail d = default;
        float dd = default;
        float r = default;
        uint it = default;
        nuint free = default;
        fixed (float* pa_ = a, pb_ = b, psigma_ = sigma, px_ = x, pw_ = work)
        {
            var pa = NzF32(pa_, &dd);
            var pb = NzF32(pb_, &dd);
            var psigma = NzF32(psigma_, &dd);
            var px = NzF32(px_, &dd);
            var pw = NzF32(pw_, &dd);
            int s = Native.NnlsWeightedF32(pa, (nuint)a.Length, (nuint)m, (nuint)n, pb, (nuint)b.Length, psigma, (nuint)sigma.Length, px, (nuint)x.Length, pw, (nuint)work.Length, &r, &it, &free, &d);
            Finish(s, &d, st);
        }
        return new NnlsResultF32(x, r, it, (int)free);
    }

    /// <summary>Solves least squares with a lower and an upper bound on each unknown. The matrix a is row-major, m by n.</summary>
    public static NnlsResultF32 BoundedLeastSquares(ReadOnlySpan<float> a, int m, int n, ReadOnlySpan<float> b, ReadOnlySpan<float> lower, ReadOnlySpan<float> upper)
    {
        State? st = null;
        var x = new float[Math.Max(0, n)];
        var work = new float[n is < 1 or > 64 ? 0 : (int)Native.NnlsWorkLen((nuint)(Math.Max(0, m)), (nuint)n)];
        NativeDetail d = default;
        float dd = default;
        float r = default;
        uint it = default;
        nuint free = default;
        fixed (float* pa_ = a, pb_ = b, plower_ = lower, pupper_ = upper, px_ = x, pw_ = work)
        {
            var pa = NzF32(pa_, &dd);
            var pb = NzF32(pb_, &dd);
            var plower = NzF32(plower_, &dd);
            var pupper = NzF32(pupper_, &dd);
            var px = NzF32(px_, &dd);
            var pw = NzF32(pw_, &dd);
            int s = Native.BoundedLeastSquaresF32(pa, (nuint)a.Length, (nuint)m, (nuint)n, pb, (nuint)b.Length, plower, (nuint)lower.Length, pupper, (nuint)upper.Length, px, (nuint)x.Length, pw, (nuint)work.Length, &r, &it, &free, &d);
            Finish(s, &d, st);
        }
        return new NnlsResultF32(x, r, it, (int)free);
    }

    /// <summary>Solves non-negative least squares with the sum of the unknowns held at total. The matrix a is row-major, m by n.</summary>
    public static NnlsResultF32 NnlsWithSumConstraint(ReadOnlySpan<float> a, int m, int n, ReadOnlySpan<float> b, float total)
    {
        State? st = null;
        var x = new float[Math.Max(0, n)];
        var work = new float[n is < 1 or > 64 ? 0 : (int)Native.NnlsWorkLen((nuint)(Math.Max(0, m) + 1), (nuint)n)];
        NativeDetail d = default;
        float dd = default;
        float r = default;
        uint it = default;
        nuint free = default;
        fixed (float* pa_ = a, pb_ = b, px_ = x, pw_ = work)
        {
            var pa = NzF32(pa_, &dd);
            var pb = NzF32(pb_, &dd);
            var px = NzF32(px_, &dd);
            var pw = NzF32(pw_, &dd);
            int s = Native.NnlsWithSumConstraintF32(pa, (nuint)a.Length, (nuint)m, (nuint)n, pb, (nuint)b.Length, total, px, (nuint)x.Length, pw, (nuint)work.Length, &r, &it, &free, &d);
            Finish(s, &d, st);
        }
        return new NnlsResultF32(x, r, it, (int)free);
    }

    /// <summary>Returns the n by n covariance of the free unknowns of an NNLS fit; unknowns at 0 give zero rows and columns.</summary>
    public static float[] NnlsCovariance(ReadOnlySpan<float> a, int m, int n, ReadOnlySpan<float> x, float residualNorm)
    {
        State? st = null;
        int size = n is < 1 or > 64 ? 0 : n * n;
        var cov = new float[size];
        var work = new float[2 * size];
        NativeDetail d = default;
        float dd = default;
        fixed (float* pa_ = a, px_ = x, pc_ = cov, pw_ = work)
        {
            var pa = NzF32(pa_, &dd);
            var px = NzF32(px_, &dd);
            var pc = NzF32(pc_, &dd);
            var pw = NzF32(pw_, &dd);
            int s = Native.NnlsCovarianceF32(pa, (nuint)a.Length, (nuint)m, (nuint)n, px, (nuint)x.Length, residualNorm, pc, (nuint)cov.Length, pw, (nuint)work.Length, &d);
            Finish(s, &d, st);
        }
        return cov;
    }
}
