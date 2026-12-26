package com.ricemath.optimsmall;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/** Replays the york case of tests/data/odr.tsv in place, with the tolerances of the Rust test. */
public final class OdrTest {
    private OdrTest() {
    }

    private static int failed;

    private static double[] list(String s) {
        String[] parts = s.split(",");
        double[] r = new double[parts.length];
        for (int i = 0; i < r.length; i++) {
            r[i] = Double.parseDouble(parts[i]);
        }
        return r;
    }

    private static void check(boolean ok, String what) {
        if (!ok) {
            System.out.println("FAIL: " + what);
            failed++;
        }
    }

    private static void line(double[] x, double[] b, double[] out) {
        out[0] = b[0] + b[1] * x[0];
    }

    private static void lineDeriv(double[] x, double[] b, double[] g, double[] xd) {
        g[0] = 1;
        g[1] = x[0];
        xd[0] = b[1];
    }

    public static void main(String[] args) throws IOException {
        List<String> lines = Files.readAllLines(Path.of("tests/data/odr.tsv"));
        Map<String, double[]> f = new HashMap<>();
        for (String l : lines) {
            String[] c = l.split("\t");
            if (!l.startsWith("#") && c[0].equals("york") && c.length == 3 && !c[1].equals("field")) {
                f.put(c[1], list(c[2]));
            }
        }
        double[] x = f.get("x");
        double[] y = f.get("y");
        double[] sx = f.get("sx");
        double[] sy = f.get("sy");
        double[] want = f.get("beta");
        double s = f.get("s")[0];
        int n = x.length;
        OptimSmall.Options tight = new OptimSmall.Options(1e-14, 1e-14, 0.0, 1e-15, 1e-15, 200, 100000);

        double[] beta = f.get("start").clone();
        OptimSmall.OdrResult r = OptimSmall.odrFit(OdrTest::line, OdrTest::lineDeriv, n, 1, 1, x, y, sx, sy, beta,
            tight);
        for (int i = 0; i < 2; i++) {
            check(Math.abs(beta[i] - want[i]) <= 1e-9 * Math.max(Math.abs(want[i]), 1.0), "odrFit beta " + i);
        }
        check(Math.abs(r.s() - s) <= 1e-9 * s, "odrFit s " + r.s());
        check(r.dof() == n - 2, "odrFit dof");

        beta = f.get("start").clone();
        r = OptimSmall.odrFitFd(OdrTest::line, n, 1, 1, x, y, sx, sy, beta, tight);
        check(Math.abs(r.s() - s) <= 1e-6 * s, "odrFitFd s " + r.s());

        beta = f.get("start").clone();
        r = OptimSmall.odrFitModel(OptimSmall.ODR_LINE, n, x, y, sx, sy, beta, tight);
        check(Math.abs(r.s() - s) <= 1e-6 * s, "odrFitModel s " + r.s());

        float[] bf = {5.0f, -0.5f};
        OptimSmall.odrFitModel(OptimSmall.ODR_LINE, n, toF(x), toF(y), toF(sx), toF(sy), bf,
            new OptimSmall.Options(1e-6, 1e-6, 0.0, 1e-6, 1e-6, 200, 100000));
        check(Math.abs(bf[0] - want[0]) <= 1e-2 * Math.abs(want[0]), "odrFitModel f32 beta " + bf[0]);

        beta = f.get("start").clone();
        try {
            OptimSmall.odrFit((v, b, o) -> {
                throw new IllegalStateException("model failed");
            }, OdrTest::lineDeriv, n, 1, 1, x, y, sx, sy, beta, tight);
            check(false, "an error in the model must be thrown");
        } catch (IllegalStateException e) {
            check("model failed".equals(e.getMessage()), "the error of the model comes back unchanged");
        }

        try {
            OptimSmall.odrFit(OdrTest::line, OdrTest::lineDeriv, n, 1, 1, x, y, sx, sy, new double[40], tight);
            check(false, "40 parameters must be rejected");
        } catch (OptimSmallException e) {
            check(e.kind() == ErrorKind.INVALID_INPUT, "40 parameters give invalid input: " + e.kind());
        }
        if (failed > 0) {
            System.exit(1);
        }
        System.out.println("odr ok");
    }

    private static float[] toF(double[] a) {
        float[] r = new float[a.length];
        for (int i = 0; i < r.length; i++) {
            r[i] = (float) a[i];
        }
        return r;
    }
}
