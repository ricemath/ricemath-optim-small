using System.Globalization;
using RiceMath.OptimSmall;

namespace RiceMath.OptimSmall.Tests;

/// <summary>Replays the calibration curve reference file of tests/data in place, with the tolerances of the Rust test.</summary>
public static class CurveTests
{
    private sealed record Row(Curve Curve, double[][] Cols);

    private static double[] List(string s) =>
        s.Length == 0 ? Array.Empty<double>() : s.Split(',').Select(v => double.Parse(v, CultureInfo.InvariantCulture)).ToArray();

    private static List<Row> Rows(string kind) =>
        File.ReadAllLines("tests/data/calibration_curves.tsv")
            .Where(l => !l.StartsWith('#'))
            .Select(l => l.Split('\t'))
            .Where(c => c[0] == kind)
            .Select(c => new Row(
                c[1] == "logistic4" ? Curve.Logistic4 : c[1] == "logistic5" ? Curve.Logistic5 : Curve.MichaelisMenten,
                c.Skip(2).Take(7).Select(List).ToArray()))
            .ToList();

    private static void Near(double a, double o, double rel, double floor, string what)
    {
        if (!(Math.Abs(a - o) <= (rel * Math.Abs(o)) + floor))
        {
            throw new InvalidOperationException($"{what}: {a:R} vs {o:R}");
        }
    }

    public static void Replay()
    {
        var rows = Rows("value");
        if (rows.Count != 24)
        {
            throw new InvalidOperationException("value rows " + rows.Count);
        }

        foreach (var r in rows)
        {
            var e = r.Cols[6];
            var g = new double[r.Cols[0].Length];
            double f = OptimSmall.CurveGradient(r.Curve, r.Cols[0], r.Cols[1][0], g);
            Near(OptimSmall.CurveValue(r.Curve, r.Cols[0], r.Cols[1][0]), e[0], 1e-13, 1e-14, "value");
            Near(f, e[0], 1e-13, 1e-14, "gradient value");
            double scale = e.Skip(1).Max(Math.Abs);
            for (int i = 0; i < g.Length; i++)
            {
                Near(g[i], e[i + 1], 1e-11, 1e-13 * scale, "gradient");
            }
        }

        foreach (var r in Rows("inverse"))
        {
            Near(OptimSmall.CurveInverse(r.Curve, r.Cols[0], r.Cols[2][0]), r.Cols[6][0], 1e-9, 0, "inverse");
        }

        foreach (var r in Rows("value_u"))
        {
            var (v, sd) = OptimSmall.CurveValueU(r.Curve, r.Cols[0], r.Cols[4], r.Cols[1][0]);
            Near(v, r.Cols[6][0], 1e-13, 1e-14, "value_u");
            Near(sd, r.Cols[6][1], 1e-9, 1e-14, "value_u sd");
        }

        foreach (var r in Rows("inverse_u"))
        {
            var (v, sd) = OptimSmall.CurveInverseU(r.Curve, r.Cols[0], r.Cols[4], r.Cols[2][0], r.Cols[5][0]);
            Near(v, r.Cols[6][0], 1e-9, 0, "inverse_u");
            Near(sd, r.Cols[6][1], 1e-7, 0, "inverse_u sd");
        }

        foreach (var r in Rows("half"))
        {
            Near(OptimSmall.CurveHalfResponse(r.Curve, r.Cols[0]), r.Cols[6][0], 1e-10, 0, "half");
        }

        foreach (var r in Rows("half_u"))
        {
            var (v, sd) = OptimSmall.CurveHalfResponseU(r.Curve, r.Cols[0], r.Cols[4]);
            Near(v, r.Cols[6][0], 1e-10, 0, "half_u");
            Near(sd, r.Cols[6][1], 1e-7, 0, "half_u sd");
        }

        foreach (var r in Rows("fit_exact"))
        {
            var p = new double[r.Cols[0].Length];
            OptimSmall.CurveStart(r.Curve, r.Cols[1], r.Cols[2], p);
            var d = OptimSmall.OptionsDefault() with { XtolAbs = 1e-13, XtolRel = 1e-13 };
            OptimSmall.CurveFit(r.Curve, r.Cols[1], r.Cols[2], r.Cols[3], p, d);
            for (int i = 0; i < p.Length; i++)
            {
                Near(p[i], r.Cols[6][i], 1e-6, 1e-6, "fit");
            }
        }

        var pf = new float[] { 0.05f, 1.3f, 0.9f, 3.2f };
        float fv = OptimSmall.CurveValue(Curve.Logistic4, pf, 1.5f);
        Near(OptimSmall.CurveInverse(Curve.Logistic4, pf, fv), 1.5, 1e-3, 0, "f32 round trip");

        var bad = Assert.Throws<OptimSmallException>(() => OptimSmall.CurveValue((Curve)9, new double[] { 0.05, 1.3, 0.9, 3.2 }, 1.0));
        if (bad.Kind != ErrorKind.InvalidInput)
        {
            throw new InvalidOperationException("kind " + bad.Kind);
        }
    }
}
