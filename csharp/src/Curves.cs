using System.Runtime.InteropServices;

namespace RiceMath.OptimSmall;

/// <summary>The calibration curves. The parameters of each curve are in docs/expansion/calibration-curves-rs.md.</summary>
public enum Curve : uint
{
    /// <summary>Four-parameter logistic, p = [a, b, ln c, d].</summary>
    Logistic4 = 0,
    /// <summary>Five-parameter logistic, p = [a, b, ln c, d, g].</summary>
    Logistic5 = 1,
    /// <summary>Michaelis-Menten, p = [vmax, ln km].</summary>
    MichaelisMenten = 2,
}

public static unsafe partial class OptimSmall
{
    /// <summary>Returns the number of workspace values that CurveFit needs for m readings; 0 when the curve is unknown.</summary>
    public static int CurveWorkLen(Curve curve, int m)
    {
        return (int)Native.CurveWorkLen((uint)curve, (nuint)m);
    }

    /// <summary>Returns the response of a calibration curve at the concentration x.</summary>
    public static double CurveValue(Curve curve, ReadOnlySpan<double> p, double x)
    {
        State? st = null;
        double r = default;
        NativeDetail d = default;
        double dd = default;
        fixed (double* pp_ = p)
        {
            var pp = Nz(pp_, &dd);
            int s = Native.CurveValue((uint)curve, pp, (nuint)p.Length, x, &r, &d);
            Finish(s, &d, st);
        }
        return r;
    }

    /// <summary>Writes the response of a calibration curve at each concentration of x into result, in one call. The spans x and result must have the same length.</summary>
    public static void CurveValueBatch(Curve curve, ReadOnlySpan<double> p, ReadOnlySpan<double> x, Span<double> result)
    {
        State? st = null;
        NativeDetail d = default;
        double dd = default;
        fixed (double* pp_ = p, px_ = x, po_ = result)
        {
            var pp = Nz(pp_, &dd);
            var px = Nz(px_, &dd);
            var po = Nz(po_, &dd);
            int s = Native.CurveValueBatch((uint)curve, pp, (nuint)p.Length, px, (nuint)x.Length, po, (nuint)result.Length, &d);
            Finish(s, &d, st);
        }
    }

    /// <summary>Writes the concentration that gives each response of y into result, in one call. The spans y and result must have the same length.</summary>
    public static void CurveInverseBatch(Curve curve, ReadOnlySpan<double> p, ReadOnlySpan<double> y, Span<double> result)
    {
        State? st = null;
        NativeDetail d = default;
        double dd = default;
        fixed (double* pp_ = p, py_ = y, po_ = result)
        {
            var pp = Nz(pp_, &dd);
            var py = Nz(py_, &dd);
            var po = Nz(po_, &dd);
            int s = Native.CurveInverseBatch((uint)curve, pp, (nuint)p.Length, py, (nuint)y.Length, po, (nuint)result.Length, &d);
            Finish(s, &d, st);
        }
    }

    /// <summary>Returns the response of a calibration curve and writes its derivatives with respect to the parameters into grad.</summary>
    public static double CurveGradient(Curve curve, ReadOnlySpan<double> p, double x, Span<double> grad)
    {
        State? st = null;
        double r = default;
        NativeDetail d = default;
        double dd = default;
        fixed (double* pp_ = p, pg_ = grad)
        {
            var pp = Nz(pp_, &dd);
            var pg = Nz(pg_, &dd);
            int s = Native.CurveGradient((uint)curve, pp, (nuint)p.Length, x, pg, (nuint)grad.Length, &r, &d);
            Finish(s, &d, st);
        }
        return r;
    }

    /// <summary>Writes start parameters for a fit of a calibration curve to the readings into p.</summary>
    public static void CurveStart(Curve curve, ReadOnlySpan<double> x, ReadOnlySpan<double> y, Span<double> p)
    {
        State? st = null;
        NativeDetail d = default;
        double dd = default;
        fixed (double* px_ = x, py_ = y, pp_ = p)
        {
            var px = Nz(px_, &dd);
            var py = Nz(py_, &dd);
            var pp = Nz(pp_, &dd);
            int s = Native.CurveStart((uint)curve, px, (nuint)x.Length, py, (nuint)y.Length, pp, (nuint)p.Length, &d);
            Finish(s, &d, st);
        }
    }

    /// <summary>Fits a calibration curve to the readings by weighted least squares. p holds the start parameters and then the fitted parameters.</summary>
    public static Minimum CurveFit(Curve curve, ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> weights, Span<double> p, Options options)
    {
        State? st = null;
        var work = new double[(int)Native.CurveWorkLen((uint)curve, (nuint)x.Length)];
        Minimum r = default;
        NativeDetail d = default;
        double dd = default;
        fixed (double* px_ = x, py_ = y, pw_ = weights, pp_ = p, pk_ = work)
        {
            var px = Nz(px_, &dd);
            var py = Nz(py_, &dd);
            var pw = Nz(pw_, &dd);
            var pp = Nz(pp_, &dd);
            var pk = Nz(pk_, &dd);
            int s = Native.CurveFit((uint)curve, px, (nuint)x.Length, py, (nuint)y.Length, pw, (nuint)weights.Length, pp, (nuint)p.Length, &options, pk, (nuint)work.Length, &r, &d);
            Finish(s, &d, st);
        }
        return r;
    }

    /// <summary>Returns the covariance matrix of the fitted parameters, row by row.</summary>
    public static double[] CurveCovariance(Curve curve, ReadOnlySpan<double> x, ReadOnlySpan<double> weights, ReadOnlySpan<double> p, double cost)
    {
        State? st = null;
        var cov = new double[p.Length * p.Length];
        var work = new double[(int)Native.CurveWorkLen((uint)curve, (nuint)x.Length)];
        NativeDetail d = default;
        double dd = default;
        fixed (double* px_ = x, pw_ = weights, pp_ = p, pc_ = cov, pk_ = work)
        {
            var px = Nz(px_, &dd);
            var pw = Nz(pw_, &dd);
            var pp = Nz(pp_, &dd);
            var pc = Nz(pc_, &dd);
            var pk = Nz(pk_, &dd);
            int s = Native.CurveCovariance((uint)curve, px, (nuint)x.Length, pw, (nuint)weights.Length, pp, (nuint)p.Length, cost, pc, (nuint)cov.Length, pk, (nuint)work.Length, &d);
            Finish(s, &d, st);
        }
        return cov;
    }

    /// <summary>Returns the response at x with its standard uncertainty.</summary>
    public static (double Value, double Sd) CurveValueU(Curve curve, ReadOnlySpan<double> p, ReadOnlySpan<double> cov, double x)
    {
        State? st = null;
        double r = default;
        double sd = default;
        NativeDetail d = default;
        double dd = default;
        fixed (double* pp_ = p, pc_ = cov)
        {
            var pp = Nz(pp_, &dd);
            var pc = Nz(pc_, &dd);
            int s = Native.CurveValueU((uint)curve, pp, (nuint)p.Length, pc, (nuint)cov.Length, x, &r, &sd, &d);
            Finish(s, &d, st);
        }
        return (r, sd);
    }

    /// <summary>Returns the concentration that gives the response y.</summary>
    public static double CurveInverse(Curve curve, ReadOnlySpan<double> p, double y)
    {
        State? st = null;
        double r = default;
        NativeDetail d = default;
        double dd = default;
        fixed (double* pp_ = p)
        {
            var pp = Nz(pp_, &dd);
            int s = Native.CurveInverse((uint)curve, pp, (nuint)p.Length, y, &r, &d);
            Finish(s, &d, st);
        }
        return r;
    }

    /// <summary>Returns the concentration that gives the response y, with its standard uncertainty.</summary>
    public static (double Value, double Sd) CurveInverseU(Curve curve, ReadOnlySpan<double> p, ReadOnlySpan<double> cov, double y, double sigmaY)
    {
        State? st = null;
        double r = default;
        double sd = default;
        NativeDetail d = default;
        double dd = default;
        fixed (double* pp_ = p, pc_ = cov)
        {
            var pp = Nz(pp_, &dd);
            var pc = Nz(pc_, &dd);
            int s = Native.CurveInverseU((uint)curve, pp, (nuint)p.Length, pc, (nuint)cov.Length, y, sigmaY, &r, &sd, &d);
            Finish(s, &d, st);
        }
        return (r, sd);
    }

    /// <summary>Returns the concentration at half of the response.</summary>
    public static double CurveHalfResponse(Curve curve, ReadOnlySpan<double> p)
    {
        State? st = null;
        double r = default;
        NativeDetail d = default;
        double dd = default;
        fixed (double* pp_ = p)
        {
            var pp = Nz(pp_, &dd);
            int s = Native.CurveHalfResponse((uint)curve, pp, (nuint)p.Length, &r, &d);
            Finish(s, &d, st);
        }
        return r;
    }

    /// <summary>Returns the concentration at half of the response, with its standard uncertainty.</summary>
    public static (double Value, double Sd) CurveHalfResponseU(Curve curve, ReadOnlySpan<double> p, ReadOnlySpan<double> cov)
    {
        State? st = null;
        double r = default;
        double sd = default;
        NativeDetail d = default;
        double dd = default;
        fixed (double* pp_ = p, pc_ = cov)
        {
            var pp = Nz(pp_, &dd);
            var pc = Nz(pc_, &dd);
            int s = Native.CurveHalfResponseU((uint)curve, pp, (nuint)p.Length, pc, (nuint)cov.Length, &r, &sd, &d);
            Finish(s, &d, st);
        }
        return (r, sd);
    }

    /// <summary>Returns the response of a calibration curve at the concentration x.</summary>
    public static float CurveValue(Curve curve, ReadOnlySpan<float> p, float x)
    {
        State? st = null;
        float r = default;
        NativeDetail d = default;
        float dd = default;
        fixed (float* pp_ = p)
        {
            var pp = NzF32(pp_, &dd);
            int s = Native.CurveValueF32((uint)curve, pp, (nuint)p.Length, x, &r, &d);
            Finish(s, &d, st);
        }
        return r;
    }

    /// <summary>Returns the response of a calibration curve and writes its derivatives with respect to the parameters into grad.</summary>
    public static float CurveGradient(Curve curve, ReadOnlySpan<float> p, float x, Span<float> grad)
    {
        State? st = null;
        float r = default;
        NativeDetail d = default;
        float dd = default;
        fixed (float* pp_ = p, pg_ = grad)
        {
            var pp = NzF32(pp_, &dd);
            var pg = NzF32(pg_, &dd);
            int s = Native.CurveGradientF32((uint)curve, pp, (nuint)p.Length, x, pg, (nuint)grad.Length, &r, &d);
            Finish(s, &d, st);
        }
        return r;
    }

    /// <summary>Writes start parameters for a fit of a calibration curve to the readings into p.</summary>
    public static void CurveStart(Curve curve, ReadOnlySpan<float> x, ReadOnlySpan<float> y, Span<float> p)
    {
        State? st = null;
        NativeDetail d = default;
        float dd = default;
        fixed (float* px_ = x, py_ = y, pp_ = p)
        {
            var px = NzF32(px_, &dd);
            var py = NzF32(py_, &dd);
            var pp = NzF32(pp_, &dd);
            int s = Native.CurveStartF32((uint)curve, px, (nuint)x.Length, py, (nuint)y.Length, pp, (nuint)p.Length, &d);
            Finish(s, &d, st);
        }
    }

    /// <summary>Fits a calibration curve to the readings by weighted least squares. p holds the start parameters and then the fitted parameters.</summary>
    public static MinimumF32 CurveFit(Curve curve, ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> weights, Span<float> p, OptionsF32 options)
    {
        State? st = null;
        var work = new float[(int)Native.CurveWorkLen((uint)curve, (nuint)x.Length)];
        MinimumF32 r = default;
        NativeDetail d = default;
        float dd = default;
        fixed (float* px_ = x, py_ = y, pw_ = weights, pp_ = p, pk_ = work)
        {
            var px = NzF32(px_, &dd);
            var py = NzF32(py_, &dd);
            var pw = NzF32(pw_, &dd);
            var pp = NzF32(pp_, &dd);
            var pk = NzF32(pk_, &dd);
            int s = Native.CurveFitF32((uint)curve, px, (nuint)x.Length, py, (nuint)y.Length, pw, (nuint)weights.Length, pp, (nuint)p.Length, &options, pk, (nuint)work.Length, &r, &d);
            Finish(s, &d, st);
        }
        return r;
    }

    /// <summary>Returns the covariance matrix of the fitted parameters, row by row.</summary>
    public static float[] CurveCovariance(Curve curve, ReadOnlySpan<float> x, ReadOnlySpan<float> weights, ReadOnlySpan<float> p, float cost)
    {
        State? st = null;
        var cov = new float[p.Length * p.Length];
        var work = new float[(int)Native.CurveWorkLen((uint)curve, (nuint)x.Length)];
        NativeDetail d = default;
        float dd = default;
        fixed (float* px_ = x, pw_ = weights, pp_ = p, pc_ = cov, pk_ = work)
        {
            var px = NzF32(px_, &dd);
            var pw = NzF32(pw_, &dd);
            var pp = NzF32(pp_, &dd);
            var pc = NzF32(pc_, &dd);
            var pk = NzF32(pk_, &dd);
            int s = Native.CurveCovarianceF32((uint)curve, px, (nuint)x.Length, pw, (nuint)weights.Length, pp, (nuint)p.Length, cost, pc, (nuint)cov.Length, pk, (nuint)work.Length, &d);
            Finish(s, &d, st);
        }
        return cov;
    }

    /// <summary>Returns the response at x with its standard uncertainty.</summary>
    public static (float Value, float Sd) CurveValueU(Curve curve, ReadOnlySpan<float> p, ReadOnlySpan<float> cov, float x)
    {
        State? st = null;
        float r = default;
        float sd = default;
        NativeDetail d = default;
        float dd = default;
        fixed (float* pp_ = p, pc_ = cov)
        {
            var pp = NzF32(pp_, &dd);
            var pc = NzF32(pc_, &dd);
            int s = Native.CurveValueUF32((uint)curve, pp, (nuint)p.Length, pc, (nuint)cov.Length, x, &r, &sd, &d);
            Finish(s, &d, st);
        }
        return (r, sd);
    }

    /// <summary>Returns the concentration that gives the response y.</summary>
    public static float CurveInverse(Curve curve, ReadOnlySpan<float> p, float y)
    {
        State? st = null;
        float r = default;
        NativeDetail d = default;
        float dd = default;
        fixed (float* pp_ = p)
        {
            var pp = NzF32(pp_, &dd);
            int s = Native.CurveInverseF32((uint)curve, pp, (nuint)p.Length, y, &r, &d);
            Finish(s, &d, st);
        }
        return r;
    }

    /// <summary>Returns the concentration that gives the response y, with its standard uncertainty.</summary>
    public static (float Value, float Sd) CurveInverseU(Curve curve, ReadOnlySpan<float> p, ReadOnlySpan<float> cov, float y, float sigmaY)
    {
        State? st = null;
        float r = default;
        float sd = default;
        NativeDetail d = default;
        float dd = default;
        fixed (float* pp_ = p, pc_ = cov)
        {
            var pp = NzF32(pp_, &dd);
            var pc = NzF32(pc_, &dd);
            int s = Native.CurveInverseUF32((uint)curve, pp, (nuint)p.Length, pc, (nuint)cov.Length, y, sigmaY, &r, &sd, &d);
            Finish(s, &d, st);
        }
        return (r, sd);
    }

    /// <summary>Returns the concentration at half of the response.</summary>
    public static float CurveHalfResponse(Curve curve, ReadOnlySpan<float> p)
    {
        State? st = null;
        float r = default;
        NativeDetail d = default;
        float dd = default;
        fixed (float* pp_ = p)
        {
            var pp = NzF32(pp_, &dd);
            int s = Native.CurveHalfResponseF32((uint)curve, pp, (nuint)p.Length, &r, &d);
            Finish(s, &d, st);
        }
        return r;
    }

    /// <summary>Returns the concentration at half of the response, with its standard uncertainty.</summary>
    public static (float Value, float Sd) CurveHalfResponseU(Curve curve, ReadOnlySpan<float> p, ReadOnlySpan<float> cov)
    {
        State? st = null;
        float r = default;
        float sd = default;
        NativeDetail d = default;
        float dd = default;
        fixed (float* pp_ = p, pc_ = cov)
        {
            var pp = NzF32(pp_, &dd);
            var pc = NzF32(pc_, &dd);
            int s = Native.CurveHalfResponseUF32((uint)curve, pp, (nuint)p.Length, pc, (nuint)cov.Length, &r, &sd, &d);
            Finish(s, &d, st);
        }
        return (r, sd);
    }
}
