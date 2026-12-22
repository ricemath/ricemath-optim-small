package com.ricemath.optimsmall;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;

/** Replays the scalar rows of tests/fixtures/cases.tsv and checks the other results by their own rules. */
public final class ReplayTest {
    private static final double EPS = Math.ulp(1.0);

    private ReplayTest() {
    }

    private static double problem(String name, double x) {
        return switch (name) {
            case "parabola" -> (x - 2) * (x - 2);
            case "cosine" -> Math.cos(x);
            case "exp_lin" -> Math.exp(x) - 2 * x;
            case "recip" -> x + 1 / x;
            case "offset" -> 1000 + (x - 0.3) * (x - 0.3);
            case "far" -> (x - 1000.25) * (x - 1000.25);
            case "edge" -> x;
            default -> Double.NaN;
        };
    }

    private static double number(String s) {
        return s.equals("-") ? Double.NaN : Double.parseDouble(s);
    }

    private static void check(boolean ok, String message) {
        if (!ok) {
            System.out.println("FAIL: " + message);
            System.exit(1);
        }
    }

    public static void main(String[] args) throws IOException {
        List<String> lines = Files.readAllLines(Path.of("tests/fixtures/cases.tsv"));
        int rows = 0;
        for (String line : lines) {
            if (line.startsWith("#") || line.startsWith("function\t")) {
                continue;
            }
            String[] c = line.split("\t");
            boolean scalar = c[0].equals("golden") || c[0].equals("brent_min");
            if (!scalar || !c[11].equals("-") || Double.isNaN(problem(c[1], 0.5))) {
                continue;
            }
            OptimSmall.Options o = OptimSmall.optionsDefault();
            double xtol = number(c[6]);
            double ftol = number(c[7]);
            o = new OptimSmall.Options(Double.isNaN(xtol) ? o.xtolAbs() : xtol, Double.isNaN(xtol) ? o.xtolRel() : xtol,
                Double.isNaN(ftol) ? o.ftolAbs() : ftol, Double.isNaN(ftol) ? o.ftolRel() : ftol, o.gtol(),
                o.maxIter(), Double.isNaN(number(c[8])) ? o.maxEvals() : (int) number(c[8]));
            String name = c[1];
            OptimSmall.Fn1 f = x -> problem(name, x);
            OptimSmall.Scalar s = c[0].equals("golden")
                ? OptimSmall.golden(f, number(c[3]), number(c[4]), o)
                : OptimSmall.brentMin(f, number(c[3]), number(c[4]), o);
            int index = Integer.parseInt(c[10]);
            double got = index == 0 ? s.x() : s.value();
            double want = number(c[12]);
            double bound = number(c[15]) * number(c[16]) * (c[14].equals("abs") ? 1.0 : EPS);
            check(Math.abs(got - want) <= bound, line + " got " + got + " want " + want + " bound " + bound);
            rows++;
        }
        check(rows > 20, "too few rows replayed: " + rows);
        // A property check of the matrix functions: the factor of [4 2; 2 3] has 2 in its first entry.
        double[] a = {4, 2, 2, 3};
        OptimSmall.choleskyFactor(a, 2);
        check(Math.abs(a[0] - 2) < 1e-12 && Math.abs(a[2] - 1) < 1e-12, "cholesky factor");
        double[] b = {8, 7};
        OptimSmall.choleskySolve(a, 2, b);
        check(Math.abs(4 * b[0] + 2 * b[1] - 8) < 1e-9 && Math.abs(2 * b[0] + 3 * b[1] - 7) < 1e-9, "cholesky solve");
        System.out.println("replay ok: " + rows + " rows");
    }
}
