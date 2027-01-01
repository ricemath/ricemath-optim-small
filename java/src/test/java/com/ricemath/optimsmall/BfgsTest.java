package com.ricemath.optimsmall;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;

/** BFGS and L-BFGS: the reference minimizers of tests/data/bfgs.tsv and the error paths. */
public final class BfgsTest {
    private BfgsTest() {
    }

    private static double quad(double[] v, double[] g) {
        int n = v.length;
        double value = 0;
        for (int i = 0; i < n; i++) {
            double ax = 0;
            for (int j = 0; j < n; j++) {
                ax += (i == j ? 10.0 + i : 1.0 / (1.0 + Math.abs(i - j))) * v[j];
            }
            double b = (i % 2 == 0 ? 1.0 : -1.0) * (i + 1) / 3.0;
            g[i] = ax - b;
            value += v[i] * (0.5 * ax - b);
        }
        return value;
    }

    private static void check(boolean ok, String message) {
        if (!ok) {
            throw new AssertionError(message);
        }
    }

    public static void main(String[] args) throws IOException {
        List<String> lines = Files.readAllLines(Path.of("tests/data/bfgs.tsv"));
        OptimSmall.Options d = OptimSmall.optionsDefault();
        OptimSmall.Options o = new OptimSmall.Options(0, 0, 0, 0, 1e-11, d.maxIter(), d.maxEvals());
        // Given workspace dimensions, when sized, then C lengths and overflow agree.
        check(OptimSmall.bfgsWorkLen(0) == 0, "empty bfgs work");
        check(OptimSmall.bfgsFdWorkLen(0) == 0, "empty fd work");
        check(OptimSmall.bfgsWorkLen(Long.MAX_VALUE) == -1L, "bfgs overflow");
        check(OptimSmall.bfgsFdWorkLen(Long.MAX_VALUE) == -1L, "fd overflow");
        int rows = 0;
        for (String line : lines.subList(2, lines.size())) {
            String[] c = line.split("\t");
            if (line.startsWith("#") || !c[1].equals("quadratic")) {
                continue;
            }
            int n = Integer.parseInt(c[2]);
            check(OptimSmall.bfgsWorkLen(n) == (long) n * n + 7L * n, "bfgs work n=" + n);
            check(OptimSmall.bfgsFdWorkLen(n) == (long) n * n + 8L * n, "fd work n=" + n);
            String[] want = c[3].split(",");
            double[] x = new double[n];
            double[] y = new double[n];
            OptimSmall.Minimum m = OptimSmall.bfgs(BfgsTest::quad, x, o);
            check(m.stop() == OptimSmall.StopReason.GRADIENT, "bfgs stop n=" + n);
            OptimSmall.lbfgs(BfgsTest::quad, y, 40, o);
            for (int i = 0; i < n; i++) {
                double w = Double.parseDouble(want[i]);
                check(Math.abs(x[i] - w) < 1e-9, "bfgs n=" + n + " i=" + i);
                check(Math.abs(y[i] - w) < 1e-9, "lbfgs n=" + n + " i=" + i);
            }
            if (n == 5) {
                double[] z = new double[n];
                double[] g = new double[n];
                OptimSmall.Options fd = new OptimSmall.Options(0, 0, 0, 0, 1e-6, d.maxIter(), d.maxEvals());
                OptimSmall.Minimum r = OptimSmall.bfgsFd(p -> quad(p, g), z, fd);
                check(r.evaluations() == r.jacobians() * 11, "bfgs_fd counts");
                for (int i = 0; i < n; i++) {
                    check(Math.abs(z[i] - Double.parseDouble(want[i])) < 1e-6, "bfgs_fd i=" + i);
                }
            }
            rows++;
        }
        check(rows > 0, "no reference rows");
        boolean invalid = false;
        try {
            OptimSmall.bfgs(BfgsTest::quad, new double[0], d);
        } catch (OptimSmallException e) {
            invalid = true;
        }
        check(invalid, "empty x must throw OptimSmallException");
        boolean kept = false;
        try {
            OptimSmall.lbfgs((p, g) -> {
                throw new IllegalStateException("cb");
            }, new double[] {1}, 3, d);
        } catch (IllegalStateException e) {
            kept = true;
        }
        check(kept, "callback exception stays Java");
        System.out.println("bfgs tests ok: " + rows + " rows");
    }
}
