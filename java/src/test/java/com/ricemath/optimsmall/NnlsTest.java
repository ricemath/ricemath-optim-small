package com.ricemath.optimsmall;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;

/** Replays the NNLS reference file and checks one invalid input. Run from the repository root. */
public final class NnlsTest {
    private NnlsTest() {
    }

    private static void check(boolean ok, String message) {
        if (!ok) {
            System.out.println("FAIL: " + message);
            System.exit(1);
        }
    }

    private static double[] nums(String s) {
        String[] p = s.split(",");
        double[] r = new double[p.length];
        for (int i = 0; i < p.length; i++) {
            r[i] = Double.parseDouble(p[i]);
        }
        return r;
    }

    public static void main(String[] args) throws IOException {
        int nn = 0;
        int nb = 0;
        for (String line : Files.readAllLines(Path.of("tests/data/nnls.tsv"))) {
            String[] f = line.split("\t");
            if (!f[0].equals("nnls") && !f[0].equals("bounded")) {
                continue;
            }
            int m = Integer.parseInt(f[2]);
            int n = Integer.parseInt(f[3]);
            double[] a = nums(f[4]);
            double[] b = nums(f[5]);
            double[] want = nums(f[7]);
            if (f[0].equals("nnls")) {
                OptimSmall.NnlsResult r = OptimSmall.nnls(a, m, n, b);
                double wr = Double.parseDouble(f[9]);
                double top = 1.0;
                for (double w : want) {
                    top = Math.max(top, Math.abs(w));
                }
                for (int j = 0; j < n; j++) {
                    check(Math.abs(r.x()[j] - want[j]) <= 1e-10 * (Math.abs(want[j]) + 1e-10 * top),
                        f[1] + " x[" + j + "]");
                }
                check(Math.abs(r.residualNorm() - wr) <= 1e-10 * wr + 1e-9, f[1] + " residual");
                nn++;
            } else {
                String[] bounds = f[6].split(";");
                OptimSmall.NnlsResult r = OptimSmall.boundedLeastSquares(a, m, n, b, nums(bounds[0]), nums(bounds[1]));
                for (int j = 0; j < n; j++) {
                    check(Math.abs(r.x()[j] - want[j]) <= 1e-9 * (1 + Math.abs(want[j])), f[1] + " x[" + j + "]");
                }
                nb++;
            }
        }
        check(nn == 80 && nb == 363, "cases " + nn + " " + nb);
        double[] a3 = {1, 0, 0, 1, 1, 1};
        double[] cov = OptimSmall.nnlsCovariance(a3, 3, 2, new double[] {1, 0}, 2.0);
        check(Math.abs(cov[0] - 1) < 1e-14 && cov[1] == 0 && cov[2] == 0 && cov[3] == 0, "covariance");
        OptimSmall.NnlsResult sum = OptimSmall.nnlsWithSumConstraint(a3, 3, 2, new double[] {0.9, 0.5, 1.2}, 1.0);
        check(Math.abs(sum.x()[0] + sum.x()[1] - 1.0) < 1e-6, "sum constraint");
        OptimSmall.NnlsResult w = OptimSmall.nnlsWeighted(a3, 3, 2, new double[] {1, 1, 2}, new double[] {1, 1, 1});
        check(w.x()[0] >= 0 && w.x()[1] >= 0, "weighted");
        OptimSmall.NnlsResultF32 f32 = OptimSmall.nnls(new float[] {1, 0, 1, 1, 1, 2}, 3, 2, new float[] {4, 2, 1});
        check(Math.abs(f32.x()[0] - 7f / 3f) < 1e-5f && f32.x()[1] == 0f, "f32");
        try {
            OptimSmall.nnls(a3, 0, 2, new double[] {1, 1});
            check(false, "no exception for m = 0");
        } catch (OptimSmallException e) {
            check(e.kind() == ErrorKind.INVALID_INPUT && !e.field().isEmpty(), "kind " + e.kind());
        }
        try {
            OptimSmall.nnls(new double[130], 2, 65, new double[] {1, 1});
            check(false, "no exception for n = 65");
        } catch (OptimSmallException e) {
            check(e.kind() == ErrorKind.INVALID_INPUT, "kind " + e.kind());
        }
        System.out.println("java nnls tests ok");
    }
}
