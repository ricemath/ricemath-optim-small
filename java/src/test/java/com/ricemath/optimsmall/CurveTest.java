package com.ricemath.optimsmall;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/** Replays the calibration curve reference file of tests/data in place, with the tolerances of the Rust test. */
public final class CurveTest {
    private CurveTest() {
    }

    private record Row(int curve, double[][] cols) {
    }

    private static int failed;

    private static double[] list(String s) {
        if (s.isEmpty()) {
            return new double[0];
        }
        String[] parts = s.split(",");
        double[] r = new double[parts.length];
        for (int i = 0; i < r.length; i++) {
            r[i] = Double.parseDouble(parts[i]);
        }
        return r;
    }

    private static List<Row> rows(List<String> lines, String kind) {
        List<Row> out = new ArrayList<>();
        for (String line : lines) {
            String[] c = line.split("\t", -1);
            if (line.startsWith("#") || !c[0].equals(kind)) {
                continue;
            }
            int curve = c[1].equals("logistic4") ? OptimSmall.LOGISTIC4
                : c[1].equals("logistic5") ? OptimSmall.LOGISTIC5 : OptimSmall.MICHAELIS_MENTEN;
            double[][] cols = new double[7][];
            for (int i = 0; i < 7; i++) {
                cols[i] = list(c[2 + i]);
            }
            out.add(new Row(curve, cols));
        }
        return out;
    }

    private static void near(double a, double o, double rel, double floor, String what) {
        if (!(Math.abs(a - o) <= rel * Math.abs(o) + floor)) {
            System.out.println("FAIL: " + what + ": " + a + " vs " + o);
            failed++;
        }
    }

    public static void main(String[] args) throws IOException {
        List<String> lines = Files.readAllLines(Path.of("tests/data/calibration_curves.tsv"));
        int n = 0;
        for (Row r : rows(lines, "value")) {
            double[] e = r.cols[6];
            OptimSmall.CurveGradient g = OptimSmall.curveGradient(r.curve, r.cols[0], r.cols[1][0]);
            near(OptimSmall.curveValue(r.curve, r.cols[0], r.cols[1][0]), e[0], 1e-13, 1e-14, "value");
            near(g.value(), e[0], 1e-13, 1e-14, "gradient value");
            double scale = 0;
            for (int i = 1; i < e.length; i++) {
                scale = Math.max(scale, Math.abs(e[i]));
            }
            for (int i = 0; i < g.gradient().length; i++) {
                near(g.gradient()[i], e[i + 1], 1e-11, 1e-13 * scale, "gradient");
            }
            n++;
        }
        for (Row r : rows(lines, "inverse")) {
            near(OptimSmall.curveInverse(r.curve, r.cols[0], r.cols[2][0]), r.cols[6][0], 1e-9, 0, "inverse");
        }
        for (Row r : rows(lines, "value_u")) {
            OptimSmall.Estimate v = OptimSmall.curveValueU(r.curve, r.cols[0], r.cols[4], r.cols[1][0]);
            near(v.value(), r.cols[6][0], 1e-13, 1e-14, "value_u");
            near(v.sd(), r.cols[6][1], 1e-9, 1e-14, "value_u sd");
        }
        for (Row r : rows(lines, "inverse_u")) {
            OptimSmall.Estimate v = OptimSmall.curveInverseU(r.curve, r.cols[0], r.cols[4], r.cols[2][0], r.cols[5][0]);
            near(v.value(), r.cols[6][0], 1e-9, 0, "inverse_u");
            near(v.sd(), r.cols[6][1], 1e-7, 0, "inverse_u sd");
        }
        for (Row r : rows(lines, "half")) {
            near(OptimSmall.curveHalfResponse(r.curve, r.cols[0]), r.cols[6][0], 1e-10, 0, "half");
        }
        for (Row r : rows(lines, "half_u")) {
            OptimSmall.Estimate v = OptimSmall.curveHalfResponseU(r.curve, r.cols[0], r.cols[4]);
            near(v.value(), r.cols[6][0], 1e-10, 0, "half_u");
            near(v.sd(), r.cols[6][1], 1e-7, 0, "half_u sd");
        }
        for (Row r : rows(lines, "fit_exact")) {
            double[] p = OptimSmall.curveStart(r.curve, r.cols[1], r.cols[2]);
            OptimSmall.Options d = OptimSmall.optionsDefault();
            OptimSmall.Options o = new OptimSmall.Options(1e-13, 1e-13, d.ftolAbs(), d.ftolRel(), d.gtol(), d.maxIter(), d.maxEvals());
            OptimSmall.curveFit(r.curve, r.cols[1], r.cols[2], r.cols[3], p, o);
            for (int i = 0; i < p.length; i++) {
                near(p[i], r.cols[6][i], 1e-6, 1e-6, "fit");
            }
        }
        float fv = OptimSmall.curveValue(OptimSmall.LOGISTIC4, new float[] {0.05f, 1.3f, 0.9f, 3.2f}, 1.5f);
        float fx = OptimSmall.curveInverse(OptimSmall.LOGISTIC4, new float[] {0.05f, 1.3f, 0.9f, 3.2f}, fv);
        near(fx, 1.5, 1e-3, 0, "f32 round trip");
        double[] bp = {0.05, 1.3, 0.9, 3.2};
        double[] bx = {0.5, 1.5, 2.5};
        double[] bv = OptimSmall.curveValueBatch(OptimSmall.LOGISTIC4, bp, bx);
        double[] bi = OptimSmall.curveInverseBatch(OptimSmall.LOGISTIC4, bp, bv);
        for (int i = 0; i < bx.length; i++) {
            near(bv[i], OptimSmall.curveValue(OptimSmall.LOGISTIC4, bp, bx[i]), 0, 0, "batch value");
            near(bi[i], bx[i], 1e-9, 0, "batch inverse");
        }
        try {
            OptimSmall.curveValue(9, new double[] {0.05, 1.3, 0.9, 3.2}, 1.0);
            System.out.println("FAIL: an unknown curve code gave no exception");
            failed++;
        } catch (OptimSmallException e) {
            if (e.kind() != ErrorKind.INVALID_INPUT) {
                System.out.println("FAIL: wrong kind " + e.kind());
                failed++;
            }
        }
        if (n != 24 || failed > 0) {
            System.out.println("FAIL: rows " + n + ", failures " + failed);
            System.exit(1);
        }
        System.out.println("curve ok: " + n + " value rows");
    }
}
