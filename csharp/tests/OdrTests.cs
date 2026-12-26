using System.Globalization;
using RiceMath.OptimSmall;

namespace RiceMath.OptimSmall.Tests;

/// <summary>Replays the york case of tests/data/odr.tsv in place, with the tolerances of the Rust test.</summary>
public static class OdrTests
{
    private static double[] List(string s) => s.Split(',').Select(v => double.Parse(v, CultureInfo.InvariantCulture)).ToArray();

    private static void Check(bool ok, string what)
    {
        if (!ok)
        {
            throw new InvalidOperationException(what);
        }
    }

    private static void Line(ReadOnlySpan<double> x, ReadOnlySpan<double> b, Span<double> o) => o[0] = b[0] + (b[1] * x[0]);

    private static void LineDeriv(ReadOnlySpan<double> x, ReadOnlySpan<double> b, Span<double> g, Span<double> xd)
    {
        g[0] = 1;
        g[1] = x[0];
        xd[0] = b[1];
    }

    public static void Replay()
    {
        var f = new Dictionary<string, double[]>();
        foreach (var l in File.ReadAllLines("tests/data/odr.tsv"))
        {
            var c = l.Split('\t');
            if (!l.StartsWith('#') && c.Length == 3 && c[0] == "york" && c[1] != "field")
            {
                f[c[1]] = List(c[2]);
            }
        }

        double[] x = f["x"], y = f["y"], sx = f["sx"], sy = f["sy"], want = f["beta"];
        double s = f["s"][0];
        int n = x.Length;
        var tight = new Options(1e-14, 1e-14, 0.0, 1e-15, 1e-15, 200, 100000);

        var beta = (double[])f["start"].Clone();
        var r = OptimSmall.OdrFit(Line, LineDeriv, n, 1, 1, x, y, sx, sy, beta, tight);
        for (int i = 0; i < 2; i++)
        {
            Check(Math.Abs(beta[i] - want[i]) <= 1e-9 * Math.Max(Math.Abs(want[i]), 1.0), "OdrFit beta " + i);
        }

        Check(Math.Abs(r.S - s) <= 1e-9 * s, "OdrFit s " + r.S);
        Check(r.Dof == (ulong)(n - 2), "OdrFit dof");

        beta = (double[])f["start"].Clone();
        r = OptimSmall.OdrFitFd(Line, n, 1, 1, x, y, sx, sy, beta, tight);
        Check(Math.Abs(r.S - s) <= 1e-6 * s, "OdrFitFd s " + r.S);

        beta = (double[])f["start"].Clone();
        r = OptimSmall.OdrFitModel(OdrModel.Line, n, x, y, sx, sy, beta, tight);
        Check(Math.Abs(r.S - s) <= 1e-6 * s, "OdrFitModel s " + r.S);

        var bf = new float[] { 5.0f, -0.5f };
        OptimSmall.OdrFitModelF32(OdrModel.Line, n, x.Select(v => (float)v).ToArray(), y.Select(v => (float)v).ToArray(), sx.Select(v => (float)v).ToArray(), sy.Select(v => (float)v).ToArray(), bf, new OptionsF32(1e-6f, 1e-6f, 0f, 1e-6f, 1e-6f, 200, 100000));
        Check(Math.Abs(bf[0] - want[0]) <= 1e-2 * Math.Abs(want[0]), "OdrFitModelF32 beta " + bf[0]);

        beta = (double[])f["start"].Clone();
        try
        {
            OptimSmall.OdrFit((v, b, o) => throw new InvalidOperationException("model failed"), LineDeriv, n, 1, 1, x, y, sx, sy, beta, tight);
            Check(false, "an error in the model must be thrown");
        }
        catch (InvalidOperationException e)
        {
            Check(e.Message == "model failed", "the error of the model comes back unchanged: " + e.Message);
        }

        try
        {
            OptimSmall.OdrFit(Line, LineDeriv, n, 1, 1, x, y, sx, sy, new double[40], tight);
            Check(false, "40 parameters must be rejected");
        }
        catch (OptimSmallException e)
        {
            Check(e.Kind == ErrorKind.InvalidInput, "40 parameters give invalid input: " + e.Kind);
        }
    }
}
