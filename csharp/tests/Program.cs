using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.OptimSmall;

namespace RiceMath.OptimSmall.Tests;

/// <summary>Console tests. The exit code is 1 when a test fails. Run from the repository root.</summary>
public static class Program
{
    private static int failures;

    public static int Main()
    {
        Run("coverage", Coverage);
        Run("replay", Replay);
        Run("replay f32", ReplayF32);
        Run("readme example", ReadmeExample);
        Run("errors", Errors);
        Run("callback exception", CallbackException);
        Run("functions", Functions);
        Run("threads", Threads);
        Run("bfgs", Bfgs);
        Run("nnls", Nnls);
        Run("curves", CurveTests.Replay);
        Run("odr", OdrTests.Replay);
        Console.WriteLine(failures == 0 ? "csharp tests ok" : $"csharp tests failed: {failures}");
        return failures == 0 ? 0 : 1;
    }

    private static void Run(string name, Action test)
    {
        try
        {
            test();
            Console.WriteLine("ok: " + name);
        }
        catch (Exception e)
        {
            failures++;
            Console.WriteLine($"FAIL: {name}: {e.GetType().Name}: {e.Message}");
        }
    }

    private static void Check(bool ok, string message)
    {
        if (!ok)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static string Camel(string snake) => string.Concat(snake.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    private static void Coverage()
    {
        string header = File.ReadAllText("capi/include/ricemath_optimsmall.h");
        string readme = File.ReadAllText("csharp/README.md");
        var listed = Regex.Matches(readme, @"`(rm_optimsmall_\w+)`").Select(m => m.Groups[1].Value).ToHashSet();
        var methods = typeof(OptimSmall).GetMethods(BindingFlags.Public | BindingFlags.Static);
        int count = 0;
        var missing = new List<string>();
        foreach (Match m in Regex.Matches(header, @"^(?:int32_t|size_t|const char \*) (rm_optimsmall_\w+)\(", RegexOptions.Multiline))
        {
            string name = m.Groups[1].Value;
            count++;
            // The number forms of this language come with their own task.
            if ((name.EndsWith("_ratio", StringComparison.Ordinal) || name.EndsWith("_i64", StringComparison.Ordinal))
                && header.Contains(" " + name[..name.LastIndexOf('_')] + "(", StringComparison.Ordinal))
            {
                continue;
            }

            bool f32 = name.EndsWith("_f32", StringComparison.Ordinal);
            string stem = name["rm_optimsmall_".Length..];
            string baseName = Camel(f32 ? stem[..^4] : stem);
            bool found = listed.Contains(name);
            foreach (var method in methods)
            {
                bool takesFloat = method.GetParameters().Any(p => p.ParameterType.ToString().Contains("Single", StringComparison.Ordinal) || p.ParameterType.Name.EndsWith("F32", StringComparison.Ordinal));
                if (!f32 && method.Name == baseName && !takesFloat && !method.ReturnType.Name.EndsWith("F32", StringComparison.Ordinal))
                {
                    found = true;
                }

                if (f32 && (method.Name == baseName + "F32" || (method.Name == baseName && (takesFloat || method.ReturnType.Name.EndsWith("F32", StringComparison.Ordinal)))))
                {
                    found = true;
                }
            }

            if (!found)
            {
                missing.Add(name);
            }
        }

        Check(count >= 59, "the header lists only " + count + " functions");
        Check(missing.Count == 0, "no C# method and no reason in csharp/README.md for: " + string.Join(", ", missing));
    }

    private static double Problem(string name, double x) => name switch
    {
        "parabola" => (x - 2) * (x - 2),
        "cosine" => Math.Cos(x),
        "exp_lin" => Math.Exp(x) - (2 * x),
        "recip" => x + (1 / x),
        "offset" => 1000 + ((x - 0.3) * (x - 0.3)),
        "far" => (x - 1000.25) * (x - 1000.25),
        "edge" => x,
        _ => double.NaN,
    };

    private static double Number(string s) => s == "-" ? double.NaN : double.Parse(s, CultureInfo.InvariantCulture);

    private static void Replay()
    {
        int rows = 0;
        double eps = Math.Pow(2, -52);
        foreach (string line in File.ReadLines("tests/fixtures/cases.tsv"))
        {
            if (line.StartsWith('#') || line.StartsWith("function\t", StringComparison.Ordinal))
            {
                continue;
            }

            string[] c = line.Split('\t');
            bool scalar = c[0] == "golden" || c[0] == "brent_min";
            if (!scalar || c[11] != "-" || double.IsNaN(Problem(c[1], 0.5)))
            {
                continue;
            }

            var o = OptimSmall.OptionsDefault();
            double xtol = Number(c[6]);
            double ftol = Number(c[7]);
            o = new Options(
                double.IsNaN(xtol) ? o.XtolAbs : xtol,
                double.IsNaN(xtol) ? o.XtolRel : xtol,
                double.IsNaN(ftol) ? o.FtolAbs : ftol,
                double.IsNaN(ftol) ? o.FtolRel : ftol,
                o.Gtol,
                o.MaxIter,
                double.IsNaN(Number(c[8])) ? o.MaxEvals : (uint)Number(c[8]));
            string problem = c[1];
            Fn1 f = x => Problem(problem, x);
            var s = c[0] == "golden"
                ? OptimSmall.Golden(f, Number(c[3]), Number(c[4]), o)
                : OptimSmall.BrentMin(f, Number(c[3]), Number(c[4]), o);
            double got = int.Parse(c[10], CultureInfo.InvariantCulture) == 0 ? s.X : s.Value;
            double want = Number(c[12]);
            double bound = Number(c[15]) * Number(c[16]) * (c[14] == "abs" ? 1.0 : eps);
            Check(Math.Abs(got - want) <= bound, $"{line}: got {got} want {want} bound {bound}");
            rows++;
        }

        Check(rows > 20, "too few rows replayed: " + rows);
        Console.WriteLine("  replayed rows: " + rows);
    }

    private static void ReadmeExample()
    {
        // csharp/README.md: golden of (x - 2)^2 on [0, 5], printed to 6 digits.
        var options = OptimSmall.OptionsDefault();
        Scalar r = OptimSmall.Golden(x => (x - 2) * (x - 2), 0.0, 5.0, options);
        Check(Math.Abs(r.X - 2.0) < 5e-7 && Math.Abs(r.Value) < 5e-7, "readme example x " + r.X + " value " + r.Value);
    }

    private static void ReplayF32()
    {
        // The f32 form must agree with the f64 form on a smooth problem at the float tolerance.
        var s = OptimSmall.Golden(x => (x - 2f) * (x - 2f), 0f, 5f, OptimSmall.OptionsDefaultF32());
        Check(Math.Abs(s.X - 2f) < 1e-3f, "f32 golden x " + s.X);
        var b = OptimSmall.BrentMin(x => (x - 2f) * (x - 2f), 0f, 5f, OptimSmall.OptionsDefaultF32());
        Check(Math.Abs(b.X - 2f) < 1e-3f, "f32 brent x " + b.X);
        double[] a = { 4, 2, 2, 3 };
        float[] af = { 4, 2, 2, 3 };
        OptimSmall.CholeskyFactor(a, 2);
        OptimSmall.CholeskyFactor(af, 2);
        Check(Math.Abs(a[0] - af[0]) < 1e-6 && Math.Abs(a[2] - af[2]) < 1e-6, "f32 cholesky differs from f64");
    }

    private static double[] Nums(string s) => s.Split(',').Select(v => double.Parse(v, CultureInfo.InvariantCulture)).ToArray();

    private static void Nnls()
    {
        int nn = 0;
        int nb = 0;
        foreach (string line in File.ReadLines("tests/data/nnls.tsv"))
        {
            string[] f = line.Split('\t');
            if (f[0] != "nnls" && f[0] != "bounded")
            {
                continue;
            }

            int m = int.Parse(f[2], CultureInfo.InvariantCulture);
            int n = int.Parse(f[3], CultureInfo.InvariantCulture);
            double[] a = Nums(f[4]);
            double[] b = Nums(f[5]);
            double[] want = Nums(f[7]);
            if (f[0] == "nnls")
            {
                var r = OptimSmall.Nnls(a, m, n, b);
                double wr = double.Parse(f[9], CultureInfo.InvariantCulture);
                double top = Math.Max(1.0, want.Max(Math.Abs));
                for (int j = 0; j < n; j++)
                {
                    Check(Math.Abs(r.X[j] - want[j]) <= 1e-10 * (Math.Abs(want[j]) + (1e-10 * top)), $"{f[1]} x[{j}]");
                }

                Check(Math.Abs(r.ResidualNorm - wr) <= (1e-10 * wr) + 1e-9, f[1] + " residual");
                nn++;
            }
            else
            {
                string[] bounds = f[6].Split(';');
                var r = OptimSmall.BoundedLeastSquares(a, m, n, b, Nums(bounds[0]), Nums(bounds[1]));
                for (int j = 0; j < n; j++)
                {
                    Check(Math.Abs(r.X[j] - want[j]) <= 1e-9 * (1 + Math.Abs(want[j])), $"{f[1]} x[{j}]");
                }

                nb++;
            }
        }

        Check(nn == 80 && nb == 363, $"cases {nn} {nb}");
        double[] a3 = { 1, 0, 0, 1, 1, 1 };
        var cov = OptimSmall.NnlsCovariance(a3, 3, 2, new double[] { 1, 0 }, 2.0);
        Check(Math.Abs(cov[0] - 1) < 1e-14 && cov[1] == 0 && cov[2] == 0 && cov[3] == 0, "covariance");
        var sum = OptimSmall.NnlsWithSumConstraint(a3, 3, 2, new double[] { 0.9, 0.5, 1.2 }, 1.0);
        Check(Math.Abs(sum.X[0] + sum.X[1] - 1.0) < 1e-6, "sum constraint");
        var w = OptimSmall.NnlsWeighted(a3, 3, 2, new double[] { 1, 1, 2 }, new double[] { 1, 1, 1 });
        Check(w.X[0] >= 0 && w.X[1] >= 0, "weighted");
        var f32 = OptimSmall.Nnls(new float[] { 1, 0, 1, 1, 1, 2 }, 3, 2, new float[] { 4, 2, 1 });
        Check(Math.Abs(f32.X[0] - (7f / 3f)) < 1e-5f && f32.X[1] == 0f, "f32");
        var bad = Assert.Throws<OptimSmallException>(() => OptimSmall.Nnls(a3, 0, 2, new double[] { 1, 1 }));
        Check(bad.Kind == ErrorKind.InvalidInput && bad.Field.Length > 0, "invalid input " + bad.Kind);
        var big = Assert.Throws<OptimSmallException>(() => OptimSmall.Nnls(new double[130], 2, 65, new double[] { 1, 1 }));
        Check(big.Kind == ErrorKind.InvalidInput, "n above 64");
    }

    private static void Errors()
    {
        var e1 = Assert.Throws<OptimSmallException>(() => OptimSmall.CholeskyFactor(new double[] { 1, 2, 2, 1 }, 2));
        Check(e1.Kind == ErrorKind.NotPositiveDefinite, "kind " + e1.Kind);
        var e2 = Assert.Throws<OptimSmallException>(() => OptimSmall.CholeskyFactor(new double[3], 2));
        Check(e2.Kind == ErrorKind.InvalidInput, "kind " + e2.Kind);
        Check(e2.Field.Length > 0 && e2.Reason.Length > 0, "field and reason are set");
        Check(e2.Position >= 0, "position " + e2.Position);
        var e3 = Assert.Throws<OptimSmallException>(() => OptimSmall.CholeskyFactor(Array.Empty<double>(), 2));
        Check(e3.Kind == ErrorKind.InvalidInput, "empty slice kind " + e3.Kind);
        var e4 = Assert.Throws<OptimSmallException>(() => OptimSmall.Golden(x => x * x, double.NaN, 1.0, OptimSmall.OptionsDefault()));
        Check(e4.Kind == ErrorKind.InvalidInput, "bad bound kind " + e4.Kind);
        Check(OptimSmall.Version().Length > 0, "version");
    }

    private static void CallbackException()
    {
        var e = Assert.Throws<InvalidOperationException>(() =>
            OptimSmall.Golden(x => throw new InvalidOperationException("from the callback"), 0.0, 5.0, OptimSmall.OptionsDefault()));
        Check(e.Message == "from the callback", "message " + e.Message);
        var v = Assert.Throws<InvalidOperationException>(() =>
            OptimSmall.LevenbergMarquardtFd((x, r) => throw new InvalidOperationException("vec"), new double[] { 1, 1 }, 3, OptimSmall.OptionsDefault()));
        Check(v.Message == "vec", "vector callback message " + v.Message);
    }

    /// <summary>Quadratic of the generator: A_ii = 10 + i, A_ij = 1 / (1 + |i - j|), b_i = (-1)^i (i + 1) / 3.</summary>
    private static double Quad(ReadOnlySpan<double> v, Span<double> g)
    {
        int n = v.Length;
        double value = 0;
        for (int i = 0; i < n; i++)
        {
            double ax = 0;
            for (int j = 0; j < n; j++)
            {
                ax += (i == j ? 10.0 + i : 1.0 / (1.0 + Math.Abs(i - j))) * v[j];
            }

            double b = (i % 2 == 0 ? 1.0 : -1.0) * (i + 1) / 3.0;
            g[i] = ax - b;
            value += v[i] * ((0.5 * ax) - b);
        }

        return value;
    }

    private static void Bfgs()
    {
        var lines = File.ReadAllLines("tests/data/bfgs.tsv").Where(l => !l.StartsWith('#')).Skip(1).Select(l => l.Split('\t')).Where(c => c[1] == "quadratic");
        var o = OptimSmall.OptionsDefault() with { XtolAbs = 0, XtolRel = 0, FtolAbs = 0, FtolRel = 0, Gtol = 1e-11 };
        foreach (var c in lines)
        {
            int n = int.Parse(c[2], CultureInfo.InvariantCulture);
            var want = c[3].Split(',').Select(v => double.Parse(v, CultureInfo.InvariantCulture)).ToArray();
            var x = new double[n];
            var m = OptimSmall.Bfgs(Quad, x, o);
            Check(m.Stop == StopReason.Gradient, "bfgs stop " + n);
            var y = new double[n];
            OptimSmall.Lbfgs(Quad, y, 40, o);
            for (int i = 0; i < n; i++)
            {
                Check(Math.Abs(x[i] - want[i]) < 1e-9, $"bfgs n={n} i={i}");
                Check(Math.Abs(y[i] - want[i]) < 1e-9, $"lbfgs n={n} i={i}");
            }

            if (n == 5)
            {
                var z = new double[n];
                var g = new double[n];
                var fd = OptimSmall.BfgsFd(p => Quad(p, g), z, o with { Gtol = 1e-6 });
                Check(fd.Evaluations == fd.Jacobians * 11, "bfgs_fd counts");
                for (int i = 0; i < n; i++)
                {
                    Check(Math.Abs(z[i] - want[i]) < 1e-6, $"bfgs_fd i={i}");
                }
            }
        }

        bool invalid = false;
        try
        {
            OptimSmall.Bfgs(Quad, Array.Empty<double>(), OptimSmall.OptionsDefault());
        }
        catch (OptimSmallException)
        {
            invalid = true;
        }

        Check(invalid, "bfgs empty x is an error");
        bool kept = false;
        try
        {
            OptimSmall.Lbfgs((_, _) => throw new InvalidOperationException("cb"), new double[] { 1 }, 3, OptimSmall.OptionsDefault());
        }
        catch (InvalidOperationException)
        {
            kept = true;
        }

        Check(kept, "callback exception stays managed");
    }

    private static void Functions()
    {
        double[] x = { -1, 1 };
        var m = OptimSmall.NelderMead(p => ((p[0] - 1) * (p[0] - 1)) + (2 * (p[1] - 2) * (p[1] - 2)), x, OptimSmall.OptionsDefault());
        Check(Math.Abs(x[0] - 1) < 1e-3 && Math.Abs(x[1] - 2) < 1e-3 && m.Value < 1e-5, $"nelder mead {x[0]} {x[1]}");
        double[] y = { -1, 1 };
        OptimSmall.Powell(p => ((p[0] - 1) * (p[0] - 1)) + (2 * (p[1] - 2) * (p[1] - 2)), y, OptimSmall.OptionsDefault());
        Check(Math.Abs(y[0] - 1) < 1e-3 && Math.Abs(y[1] - 2) < 1e-3, "powell");
        double[] g = { 3, 4 };
        var grad = OptimSmall.GradientFd(p => (p[0] * p[0]) + (p[1] * p[1]), g);
        Check(Math.Abs(grad.Values[0] - 6) < 1e-4 && Math.Abs(grad.Values[1] - 8) < 1e-4 && grad.Evaluations > 0, "gradient");
        var d = OptimSmall.DerivativeRichardson(Math.Sin, 0.0);
        Check(Math.Abs(d.Value - 1) < 1e-8, "derivative " + d.Value);
        // Fit y = a * exp(b * t) to exact data.
        double[] t = { 0, 1, 2, 3 };
        double[] data = t.Select(v => 2 * Math.Exp(0.5 * v)).ToArray();
        double[] fit = { 1, 0.1 };
        var lm = OptimSmall.LevenbergMarquardtFd(
            (p, r) =>
            {
                for (int i = 0; i < t.Length; i++)
                {
                    r[i] = (p[0] * Math.Exp(p[1] * t[i])) - data[i];
                }
            },
            fit,
            t.Length,
            OptimSmall.OptionsDefault());
        Check(Math.Abs(fit[0] - 2) < 1e-4 && Math.Abs(fit[1] - 0.5) < 1e-4 && lm.Value < 1e-8, $"lm {fit[0]} {fit[1]}");
        double[] l = { 4, 2, 2, 3 };
        OptimSmall.CholeskyFactor(l, 2);
        double[] b = { 8, 7 };
        OptimSmall.CholeskySolve(l, 2, b);
        Check(Math.Abs((4 * b[0]) + (2 * b[1]) - 8) < 1e-9 && Math.Abs((2 * b[0]) + (3 * b[1]) - 7) < 1e-9, "cholesky solve");
        var inv = OptimSmall.CholeskyInverse(l, 2);
        Check(Math.Abs(inv[0] - 0.375) < 1e-12, "cholesky inverse " + inv[0]);
        Check(Math.Abs(OptimSmall.CholeskyLogdet(l, 2) - Math.Log(8)) < 1e-12, "logdet");
        var br = OptimSmall.BracketMin(x => (x - 2) * (x - 2), 0.0, 1.0, OptimSmall.OptionsDefault());
        Check(br.Fb <= br.Fa && br.Fb <= br.Fc, "bracket");
    }

    private static void Threads()
    {
        var errors = new List<string>();
        var threads = Enumerable.Range(0, 4).Select(id => new Thread(() =>
        {
            try
            {
                for (int i = 0; i < 200; i++)
                {
                    double c = id + 1;
                    var s = OptimSmall.Golden(x => (x - c) * (x - c), 0.0, 10.0, OptimSmall.OptionsDefault());
                    if (Math.Abs(s.X - c) > 1e-4)
                    {
                        throw new InvalidOperationException($"thread {id} got {s.X}");
                    }
                }
            }
            catch (Exception e)
            {
                lock (errors)
                {
                    errors.Add(e.Message);
                }
            }
        })).ToList();
        threads.ForEach(t => t.Start());
        threads.ForEach(t => t.Join());
        Check(errors.Count == 0, string.Join("; ", errors));
    }
}

internal static class Assert
{
    public static T Throws<T>(Action action, [System.Runtime.CompilerServices.CallerLineNumber] int line = 0)
        where T : Exception
    {
        try
        {
            action();
        }
        catch (T e)
        {
            return e;
        }

        throw new InvalidOperationException("no exception of type " + typeof(T).Name + " at line " + line);
    }
}
