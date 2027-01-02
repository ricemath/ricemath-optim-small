package com.ricemath.optimsmall;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.util.ArrayList;
import java.util.List;

/**
 * Small searches for a minimum, curve fitting and matrix helpers. Each method calls the C library
 * through the Foreign Function and Memory API. A method with float arguments runs the f32 form of
 * the library. Methods that take an array and change it, change the array in place.
 */
@SuppressWarnings({"restricted", "overloads"})
public final class OptimSmall {
    private OptimSmall() {
    }

    /** A function of one number (f64). */
    @FunctionalInterface
    public interface Fn1 {
        /**
         * Computes the value.
         *
         * @param x the point
         * @return the value at the point
         */
        double apply(double x);
    }

    /** A function of one number (f32). */
    @FunctionalInterface
    public interface Fn1F32 {
        /**
         * Computes the value.
         *
         * @param x the point
         * @return the value at the point
         */
        float apply(float x);
    }

    /** A function of a vector that gives one number (f64). */
    @FunctionalInterface
    public interface FnN {
        /**
         * Computes the value.
         *
         * @param x the point
         * @return the value at the point
         */
        double apply(double[] x);
    }

    /** A function of a vector that gives its value and its gradient (f64). */
    @FunctionalInterface
    public interface FnGrad {
        /**
         * Computes the value and fills the gradient.
         *
         * @param x the point
         * @param g the gradient to fill, the same length as x
         * @return the value at the point
         */
        double apply(double[] x, double[] g);
    }

    /** A function of a vector that gives its value and its gradient (f32). */
    @FunctionalInterface
    public interface FnGradF32 {
        /**
         * Computes the value and fills the gradient.
         *
         * @param x the point
         * @param g the gradient to fill, the same length as x
         * @return the value at the point
         */
        float apply(float[] x, float[] g);
    }

    /** A function of a vector that gives one number (f32). */
    @FunctionalInterface
    public interface FnNF32 {
        /**
         * Computes the value.
         *
         * @param x the point
         * @return the value at the point
         */
        float apply(float[] x);
    }

    /** A function of a vector that fills an output array (f64). */
    @FunctionalInterface
    public interface FnVec {
        /**
         * Fills the output.
         *
         * @param x the point
         * @param out the array that the function fills
         */
        void apply(double[] x, double[] out);
    }

    /** A function of a vector that fills an output array (f32). */
    @FunctionalInterface
    public interface FnVecF32 {
        /**
         * Fills the output.
         *
         * @param x the point
         * @param out the array that the function fills
         */
        void apply(float[] x, float[] out);
    }

    /** Why a search stopped. */
    public enum StopReason {
        /** The method tolerance was met. */
        TOLERANCE,
        /** The gradient tolerance was met. */
        GRADIENT,
        /** The step was small. */
        SMALL_STEP,
        /** No new point could be made. */
        NO_PROGRESS,
        /** An unrecognized stop reason. */
        UNKNOWN;

        static StopReason of(int code) {
            return switch (code) {
                case 0 -> TOLERANCE;
                case 1 -> GRADIENT;
                case 2 -> SMALL_STEP;
                case 3 -> NO_PROGRESS;
                default -> UNKNOWN;
            };
        }
    }

    /**
     * Tolerances and limits.
     *
     * @param xtolAbs absolute tolerance on the point
     * @param xtolRel relative tolerance on the point
     * @param ftolAbs absolute tolerance on the value
     * @param ftolRel relative tolerance on the value
     * @param gtol tolerance on the gradient
     * @param maxIter the most iterations
     * @param maxEvals the most function evaluations
     */
    public record Options(double xtolAbs, double xtolRel, double ftolAbs, double ftolRel, double gtol,
                          int maxIter, int maxEvals) {
    }

    /**
     * The result of a non-negative or bounded least-squares fit.
     *
     * @param x the unknowns
     * @param residualNorm the length of b - A x
     * @param iterations the passes that were made
     * @param freeCount the number of unknowns that are not at a bound
     */
    public record NnlsResult(double[] x, double residualNorm, int iterations, int freeCount) {
    }

    /**
     * The result of a non-negative or bounded least-squares fit (f32 form).
     *
     * @param x the unknowns
     * @param residualNorm the length of b - A x
     * @param iterations the passes that were made
     * @param freeCount the number of unknowns that are not at a bound
     */
    public record NnlsResultF32(float[] x, float residualNorm, int iterations, int freeCount) {
    }

    /**
     * The result of a search on an interval.
     *
     * @param x the point of the minimum
     * @param value the value at the point
     * @param lo the lower end of the final interval
     * @param hi the upper end of the final interval
     * @param iterations the iterations that were made
     * @param evaluations the function evaluations that were made
     * @param stop why the search stopped
     */
    public record Scalar(double x, double value, double lo, double hi, int iterations, int evaluations,
                         StopReason stop) {
    }

    /**
     * A downhill bracket: the value at b is lower than at a and at c.
     *
     * @param a the left point
     * @param b the middle point
     * @param c the right point
     * @param fa the value at a
     * @param fb the value at b
     * @param fc the value at c
     * @param evaluations the function evaluations that were made
     */
    public record Bracket(double a, double b, double c, double fa, double fb, double fc, int evaluations) {
    }

    /**
     * The result of a search in more than one dimension. The point is in the array that you pass.
     *
     * @param value the value at the point
     * @param iterations the iterations that were made
     * @param evaluations the function evaluations that were made
     * @param jacobians the Jacobian evaluations that were made (-1 when not known)
     * @param stop why the search stopped
     */
    public record Minimum(double value, int iterations, int evaluations, int jacobians, StopReason stop) {
    }

    /**
     * Numbers that come from a finite-difference method.
     *
     * @param values the numbers, row by row for a matrix
     * @param evaluations the function evaluations that were made
     */
    public record Evaluated(double[] values, int evaluations) {
    }

    /**
     * A derivative.
     *
     * @param value the derivative
     * @param evaluations the function evaluations that were made
     */
    public record Derivative(double value, int evaluations) {
    }

    // ---- fits with errors in both axes

    /** The model number of a straight line, beta = [a, b]. */
    public static final int ODR_LINE = 0;

    /** The model number of a polynomial of degree 0 to 5; beta holds the coefficients, lowest first. */
    public static final int ODR_POLYNOMIAL = 1;

    /** The model number of a exp(b x), beta = [a, b]. */
    public static final int ODR_EXPONENTIAL = 2;

    /** The model number of a x^b, beta = [a, b]. */
    public static final int ODR_POWER = 3;

    /** The model number of the circle, beta = [cx, cy, r]. */
    public static final int ODR_CIRCLE = 4;

    /** A model of a fit with errors in both axes: it fills the q values of the model at one point. */
    @FunctionalInterface
    public interface FnOdr {
        /**
         * Fills the output.
         *
         * @param x the m values of the point
         * @param beta the p parameters
         * @param out the q values to fill
         */
        void apply(double[] x, double[] beta, double[] out);
    }

    /** The derivatives of a model of a fit with errors in both axes. */
    @FunctionalInterface
    public interface FnOdrDeriv {
        /**
         * Fills the derivatives.
         *
         * @param x the m values of the point
         * @param beta the p parameters
         * @param g the derivatives with respect to the parameters, q rows of p
         * @param xd the derivatives with respect to x, q rows of m
         */
        void apply(double[] x, double[] beta, double[] g, double[] xd);
    }

    /**
     * The result of a fit with errors in both axes. The fitted parameters are in the array that you pass.
     *
     * @param s the sum of squares
     * @param scale the scale of the errors, NaN when not known
     * @param dof the degrees of freedom
     * @param iterations the iterations that were made
     * @param evaluations the model evaluations that were made
     * @param stop why the fit stopped
     * @param delta the corrections of x, row by row
     * @param cov the covariance of the parameters, row by row
     */
    public record OdrResult(double s, double scale, long dof, int iterations, int evaluations, StopReason stop,
                            double[] delta, double[] cov) {
    }

    /**
     * Returns the number of work values that a fit with errors in both axes needs.
     *
     * @param n the number of points
     * @param p the number of parameters
     * @param m the number of x values of a point
     * @param q the number of model values of a point
     * @return the length
     */
    public static long odrWorkLen(int n, int p, int m, int q) {
        return (Long) Native.invoke("rm_optimsmall_odr_work_len", ValueLayout.JAVA_LONG, (long) n, (long) p,
            (long) m, (long) q);
    }

    private static OdrResult odr(boolean f32, String base, FnOdr model, FnOdrDeriv deriv, int n, int m, int q,
                                 double[][] data, byte[] fixed, double[] beta, Options o) {
        int p = beta.length;
        try (Call c = new Call(f32)) {
            long wl = odrWorkLen(n, p, m, q);
            List<Object> a = new ArrayList<>();
            a.add(c.stubOdr(model));
            if (deriv != null) {
                a.add(c.stubOdrDeriv(deriv));
            }
            a.add(MemorySegment.NULL);
            a.add((long) n);
            a.add((long) m);
            a.add((long) q);
            for (int i = 0; i < data.length; i++) {
                if (i == data.length - 2 && fixed != null) {
                    a.add(c.bytesIn(fixed));
                    a.add((long) fixed.length);
                }
                a.add(c.in(data[i]));
                a.add((long) data[i].length);
            }
            MemorySegment delta = c.out((long) n * m);
            MemorySegment cov = c.out((long) p * p);
            MemorySegment work = c.out(wl);
            MemorySegment out = c.bytes(48);
            a.add(c.inout(beta));
            a.add((long) p);
            a.add(delta);
            a.add((long) n * m);
            a.add(cov);
            a.add((long) p * p);
            a.add(c.options(o));
            a.add(work);
            a.add(wl);
            a.add(out);
            c.run(base, a.toArray());
            return odrResult(c, out, c.read(delta, n * m), c.read(cov, p * p));
        }
    }

    private static OdrResult odrResult(Call c, MemorySegment s, double[] delta, double[] cov) {
        long at = c.size() == 4 ? 8 : 16;
        return new OdrResult(c.value(s, 0), c.value(s, 1), s.get(ValueLayout.JAVA_LONG, at),
            s.get(ValueLayout.JAVA_INT, at + 8), s.get(ValueLayout.JAVA_INT, at + 12),
            StopReason.of(s.get(ValueLayout.JAVA_INT, at + 16)), delta, cov);
    }

    private static OdrResult odrF(String base, FnOdr model, FnOdrDeriv deriv, int n, int m, int q, float[][] data,
                                  byte[] fixed, float[] beta, Options o) {
        double[][] d = new double[data.length][];
        for (int i = 0; i < d.length; i++) {
            d[i] = toD(data[i]);
        }
        double[] t = toD(beta);
        try {
            return odr(true, base, model, deriv, n, m, q, d, fixed, t, o);
        } finally {
            fromD(t, beta);
        }
    }

    private static byte[] flags(boolean[] fixed) {
        byte[] r = new byte[fixed.length];
        for (int i = 0; i < r.length; i++) {
            r[i] = (byte) (fixed[i] ? 1 : 0);
        }
        return r;
    }

    /**
     * Fits a model to points with errors in x and in y (orthogonal distance regression).
     *
     * @param model the model
     * @param deriv the derivatives of the model
     * @param n the number of points
     * @param m the number of x values of a point
     * @param q the number of model values of a point
     * @param x the x values, n rows of m
     * @param y the y values, n rows of q
     * @param sigmaX the errors of x, as many as x
     * @param sigmaY the errors of y, as many as y
     * @param beta the start parameters; they hold the fitted parameters after the call
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static OdrResult odrFit(FnOdr model, FnOdrDeriv deriv, int n, int m, int q, double[] x, double[] y,
                                   double[] sigmaX, double[] sigmaY, double[] beta, Options o) {
        return odr(false, "odr_fit", model, deriv, n, m, q, new double[][] {x, y, sigmaX, sigmaY}, null, beta, o);
    }

    /**
     * Fits a model to points with errors in x and in y (f32 form). The model works on doubles.
     *
     * @param model the model
     * @param deriv the derivatives of the model
     * @param n the number of points
     * @param m the number of x values of a point
     * @param q the number of model values of a point
     * @param x the x values, n rows of m
     * @param y the y values, n rows of q
     * @param sigmaX the errors of x
     * @param sigmaY the errors of y
     * @param beta the start parameters; they hold the fitted parameters after the call
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static OdrResult odrFit(FnOdr model, FnOdrDeriv deriv, int n, int m, int q, float[] x, float[] y,
                                   float[] sigmaX, float[] sigmaY, float[] beta, Options o) {
        return odrF("odr_fit", model, deriv, n, m, q, new float[][] {x, y, sigmaX, sigmaY}, null, beta, o);
    }

    /**
     * Fits a model with errors in x and in y; the derivatives come from finite differences.
     *
     * @param model the model
     * @param n the number of points
     * @param m the number of x values of a point
     * @param q the number of model values of a point
     * @param x the x values, n rows of m
     * @param y the y values, n rows of q
     * @param sigmaX the errors of x
     * @param sigmaY the errors of y
     * @param beta the start parameters; they hold the fitted parameters after the call
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static OdrResult odrFitFd(FnOdr model, int n, int m, int q, double[] x, double[] y, double[] sigmaX,
                                     double[] sigmaY, double[] beta, Options o) {
        return odr(false, "odr_fit_fd", model, null, n, m, q, new double[][] {x, y, sigmaX, sigmaY}, null, beta,
            o);
    }

    /**
     * Fits a model with errors in x and in y; the derivatives come from finite differences (f32 form).
     *
     * @param model the model
     * @param n the number of points
     * @param m the number of x values of a point
     * @param q the number of model values of a point
     * @param x the x values, n rows of m
     * @param y the y values, n rows of q
     * @param sigmaX the errors of x
     * @param sigmaY the errors of y
     * @param beta the start parameters; they hold the fitted parameters after the call
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static OdrResult odrFitFd(FnOdr model, int n, int m, int q, float[] x, float[] y, float[] sigmaX,
                                     float[] sigmaY, float[] beta, Options o) {
        return odrF("odr_fit_fd", model, null, n, m, q, new float[][] {x, y, sigmaX, sigmaY}, null, beta, o);
    }

    /**
     * Fits a model with errors in x and in y with a covariance matrix of the errors of each point.
     *
     * @param model the model
     * @param deriv the derivatives of the model
     * @param n the number of points
     * @param m the number of x values of a point
     * @param q the number of model values of a point
     * @param x the x values, n rows of m
     * @param y the y values, n rows of q
     * @param errCov the covariance of the errors, one block for each point
     * @param beta the start parameters; they hold the fitted parameters after the call
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static OdrResult odrFitCov(FnOdr model, FnOdrDeriv deriv, int n, int m, int q, double[] x, double[] y,
                                      double[] errCov, double[] beta, Options o) {
        return odr(false, "odr_fit_cov", model, deriv, n, m, q, new double[][] {x, y, errCov}, null, beta, o);
    }

    /**
     * Fits a model with errors in x and in y with a covariance matrix of the errors (f32 form).
     *
     * @param model the model
     * @param deriv the derivatives of the model
     * @param n the number of points
     * @param m the number of x values of a point
     * @param q the number of model values of a point
     * @param x the x values, n rows of m
     * @param y the y values, n rows of q
     * @param errCov the covariance of the errors, one block for each point
     * @param beta the start parameters; they hold the fitted parameters after the call
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static OdrResult odrFitCov(FnOdr model, FnOdrDeriv deriv, int n, int m, int q, float[] x, float[] y,
                                      float[] errCov, float[] beta, Options o) {
        return odrF("odr_fit_cov", model, deriv, n, m, q, new float[][] {x, y, errCov}, null, beta, o);
    }

    /**
     * Fits an implicit model (the model is zero on the curve) with errors in x and in y.
     *
     * @param model the model
     * @param deriv the derivatives of the model
     * @param n the number of points
     * @param m the number of x values of a point
     * @param q the number of model values of a point
     * @param x the x values, n rows of m
     * @param y the y values, n rows of q
     * @param sigmaX the errors of x
     * @param sigmaY the errors of y
     * @param beta the start parameters; they hold the fitted parameters after the call
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static OdrResult odrFitImplicit(FnOdr model, FnOdrDeriv deriv, int n, int m, int q, double[] x,
                                           double[] y, double[] sigmaX, double[] sigmaY, double[] beta, Options o) {
        return odr(false, "odr_fit_implicit", model, deriv, n, m, q, new double[][] {x, y, sigmaX, sigmaY}, null,
            beta, o);
    }

    /**
     * Fits an implicit model with errors in x and in y (f32 form).
     *
     * @param model the model
     * @param deriv the derivatives of the model
     * @param n the number of points
     * @param m the number of x values of a point
     * @param q the number of model values of a point
     * @param x the x values, n rows of m
     * @param y the y values, n rows of q
     * @param sigmaX the errors of x
     * @param sigmaY the errors of y
     * @param beta the start parameters; they hold the fitted parameters after the call
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static OdrResult odrFitImplicit(FnOdr model, FnOdrDeriv deriv, int n, int m, int q, float[] x,
                                           float[] y, float[] sigmaX, float[] sigmaY, float[] beta, Options o) {
        return odrF("odr_fit_implicit", model, deriv, n, m, q, new float[][] {x, y, sigmaX, sigmaY}, null, beta,
            o);
    }

    /**
     * Fits a model with errors in x and in y, with fixed parameters and bounds.
     *
     * @param model the model
     * @param deriv the derivatives of the model
     * @param n the number of points
     * @param m the number of x values of a point
     * @param q the number of model values of a point
     * @param x the x values, n rows of m
     * @param y the y values, n rows of q
     * @param sigmaX the errors of x
     * @param sigmaY the errors of y
     * @param fixed one flag for each parameter: true keeps the start value
     * @param lower the lower bounds of the parameters
     * @param upper the upper bounds of the parameters
     * @param beta the start parameters; they hold the fitted parameters after the call
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static OdrResult odrFixed(FnOdr model, FnOdrDeriv deriv, int n, int m, int q, double[] x, double[] y,
                                     double[] sigmaX, double[] sigmaY, boolean[] fixed, double[] lower,
                                     double[] upper, double[] beta, Options o) {
        return odr(false, "odr_fixed", model, deriv, n, m, q,
            new double[][] {x, y, sigmaX, sigmaY, lower, upper}, flags(fixed), beta, o);
    }

    /**
     * Fits a model with errors in x and in y, with fixed parameters and bounds (f32 form).
     *
     * @param model the model
     * @param deriv the derivatives of the model
     * @param n the number of points
     * @param m the number of x values of a point
     * @param q the number of model values of a point
     * @param x the x values, n rows of m
     * @param y the y values, n rows of q
     * @param sigmaX the errors of x
     * @param sigmaY the errors of y
     * @param fixed one flag for each parameter: true keeps the start value
     * @param lower the lower bounds of the parameters
     * @param upper the upper bounds of the parameters
     * @param beta the start parameters; they hold the fitted parameters after the call
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static OdrResult odrFixed(FnOdr model, FnOdrDeriv deriv, int n, int m, int q, float[] x, float[] y,
                                     float[] sigmaX, float[] sigmaY, boolean[] fixed, float[] lower,
                                     float[] upper, float[] beta, Options o) {
        return odrF("odr_fixed", model, deriv, n, m, q, new float[][] {x, y, sigmaX, sigmaY, lower, upper},
            flags(fixed), beta, o);
    }

    /**
     * Fits a fixed model (a line, a polynomial, a exp(b x), a x^b or the circle) with errors in x and in y.
     *
     * @param model the model number: {@link #ODR_LINE}, {@link #ODR_POLYNOMIAL}, {@link #ODR_EXPONENTIAL},
     *     {@link #ODR_POWER} or {@link #ODR_CIRCLE}
     * @param n the number of points
     * @param x the x values
     * @param y the y values
     * @param sigmaX the errors of x
     * @param sigmaY the errors of y
     * @param beta the start parameters; they hold the fitted parameters after the call
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static OdrResult odrFitModel(int model, int n, double[] x, double[] y, double[] sigmaX,
                                        double[] sigmaY, double[] beta, Options o) {
        return odrModel(false, model, n, new double[][] {x, y, sigmaX, sigmaY}, beta, o);
    }

    /**
     * Fits a fixed model with errors in x and in y (f32 form).
     *
     * @param model the model number
     * @param n the number of points
     * @param x the x values
     * @param y the y values
     * @param sigmaX the errors of x
     * @param sigmaY the errors of y
     * @param beta the start parameters; they hold the fitted parameters after the call
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static OdrResult odrFitModel(int model, int n, float[] x, float[] y, float[] sigmaX, float[] sigmaY,
                                        float[] beta, Options o) {
        double[] t = toD(beta);
        try {
            return odrModel(true, model, n, new double[][] {toD(x), toD(y), toD(sigmaX), toD(sigmaY)}, t, o);
        } finally {
            fromD(t, beta);
        }
    }

    private static OdrResult odrModel(boolean f32, int model, int n, double[][] data, double[] beta, Options o) {
        int p = beta.length;
        int m = model == ODR_CIRCLE ? 2 : 1;
        try (Call c = new Call(f32)) {
            long wl = odrWorkLen(n, p, m, 1);
            MemorySegment delta = c.out((long) n * m);
            MemorySegment cov = c.out((long) p * p);
            MemorySegment work = c.out(wl);
            MemorySegment out = c.bytes(48);
            c.run("odr_fit_model", model, (long) n, c.in(data[0]), (long) data[0].length, c.in(data[1]),
                (long) data[1].length, c.in(data[2]), (long) data[2].length, c.in(data[3]),
                (long) data[3].length, c.inout(beta), (long) p, delta, (long) n * m, cov, (long) p * p,
                c.options(o), work, wl, out);
            return odrResult(c, out, c.read(delta, n * m), c.read(cov, p * p));
        }
    }

    // ---- helpers

    private static double[] toD(float[] a) {
        double[] r = new double[a.length];
        for (int i = 0; i < a.length; i++) {
            r[i] = a[i];
        }
        return r;
    }

    private static void fromD(double[] src, float[] dst) {
        for (int i = 0; i < dst.length; i++) {
            dst[i] = (float) src[i];
        }
    }

    private static Fn1 w(Fn1F32 f) {
        return x -> f.apply((float) x);
    }

    private static FnN w(FnNF32 f) {
        return x -> {
            float[] t = new float[x.length];
            fromD(x, t);
            return f.apply(t);
        };
    }

    private static FnGrad w(FnGradF32 f) {
        return (x, g) -> {
            float[] t = new float[x.length];
            float[] u = new float[x.length];
            fromD(x, t);
            float v = f.apply(t, u);
            for (int i = 0; i < u.length; i++) {
                g[i] = u[i];
            }
            return v;
        };
    }

    private static FnVec w(FnVecF32 f) {
        return (x, out) -> {
            float[] t = new float[x.length];
            float[] o = new float[out.length];
            fromD(x, t);
            f.apply(t, o);
            for (int i = 0; i < o.length; i++) {
                out[i] = o[i];
            }
        };
    }

    /**
     * Gives the number of scalars needed by BFGS.
     * @param n number of variables, interpreted as an unsigned C size
     * @return workspace length, or unsigned SIZE_MAX (-1L) on overflow
     */
    public static long bfgsWorkLen(long n) {
        return len("bfgs_work_len", n);
    }

    /**
     * Gives the number of scalars needed by BFGS with finite differences.
     * @param n number of variables, interpreted as an unsigned C size
     * @return workspace length, or unsigned SIZE_MAX (-1L) on overflow
     */
    public static long bfgsFdWorkLen(long n) {
        return len("bfgs_fd_work_len", n);
    }

    private static long len(String name, long... args) {
        Object[] boxed = new Object[args.length];
        for (int i = 0; i < args.length; i++) {
            boxed[i] = args[i];
        }
        return (Long) Native.invoke("rm_optimsmall_" + name, ValueLayout.JAVA_LONG, boxed);
    }

    private static StopReason stop(MemorySegment s, long at) {
        return StopReason.of(s.get(ValueLayout.JAVA_INT, at));
    }

    private static Minimum minimum(Call c, MemorySegment s) {
        int b = c.size();
        return new Minimum(c.value(s, 0), s.get(ValueLayout.JAVA_INT, b), s.get(ValueLayout.JAVA_INT, b + 4),
            s.get(ValueLayout.JAVA_INT, b + 8), stop(s, b + 12));
    }

    // ---- calibration curves

    /** The curve code of the four-parameter logistic, p = [a, b, ln c, d]. */
    public static final int LOGISTIC4 = 0;

    /** The curve code of the five-parameter logistic, p = [a, b, ln c, d, g]. */
    public static final int LOGISTIC5 = 1;

    /** The curve code of the Michaelis-Menten curve, p = [vmax, ln km]. */
    public static final int MICHAELIS_MENTEN = 2;

    /**
     * A curve value with its derivatives.
     *
     * @param value the value of the curve
     * @param gradient the derivatives with respect to the parameters
     */
    public record CurveGradient(double value, double[] gradient) {
    }

    /**
     * A number with its standard uncertainty.
     *
     * @param value the number
     * @param sd the standard uncertainty of the number
     */
    public record Estimate(double value, double sd) {
    }

    private static double curveScalar(boolean f32, String base, int curve, double[] p, Double x) {
        try (Call c = new Call(f32)) {
            MemorySegment out = c.out(1);
            if (x == null) {
                c.run(base, curve, c.in(p), (long) p.length, out);
            } else {
                c.run(base, curve, c.in(p), (long) p.length, c.num(x), out);
            }
            return c.value(out, 0);
        }
    }

    private static Estimate curvePair(boolean f32, String base, int curve, double[] p, double[] cov, Double[] more) {
        try (Call c = new Call(f32)) {
            MemorySegment v = c.out(1);
            MemorySegment s = c.out(1);
            Object[] args = new Object[5 + more.length + 2];
            args[0] = curve;
            args[1] = c.in(p);
            args[2] = (long) p.length;
            args[3] = c.in(cov);
            args[4] = (long) cov.length;
            for (int i = 0; i < more.length; i++) {
                args[5 + i] = c.num(more[i]);
            }
            args[5 + more.length] = v;
            args[6 + more.length] = s;
            c.run(base, args);
            return new Estimate(c.value(v, 0), c.value(s, 0));
        }
    }

    /**
     * Returns the number of workspace values that {@link #curveFit(int, double[], double[], double[], double[],
     * Options)} needs.
     *
     * @param curve the curve code, {@link #LOGISTIC4}, {@link #LOGISTIC5} or {@link #MICHAELIS_MENTEN}
     * @param m the number of readings
     * @return the length, or 0 when the curve code is unknown
     */
    public static long curveWorkLen(int curve, int m) {
        return (Long) Native.invoke("rm_optimsmall_curve_work_len", ValueLayout.JAVA_LONG, curve, (long) m);
    }

    /**
     * Returns the value of a calibration curve.
     *
     * @param curve the curve code
     * @param p the parameters of the curve
     * @param x the concentration, above zero
     * @return the response
     * @throws OptimSmallException when an input is invalid
     */
    public static double curveValue(int curve, double[] p, double x) {
        return curveScalar(false, "curve_value", curve, p, x);
    }

    /**
     * Returns the value of a calibration curve (f32 form).
     *
     * @param curve the curve code
     * @param p the parameters of the curve
     * @param x the concentration, above zero
     * @return the response
     * @throws OptimSmallException when an input is invalid
     */
    public static float curveValue(int curve, float[] p, float x) {
        return (float) curveScalar(true, "curve_value", curve, toD(p), (double) x);
    }

    private static double[] curveBatch(String base, int curve, double[] p, double[] v) {
        try (Call c = new Call(false)) {
            MemorySegment out = c.out(v.length);
            c.run(base, curve, c.in(p), (long) p.length, c.in(v), (long) v.length, out, (long) v.length);
            return c.read(out, v.length);
        }
    }

    /**
     * Returns the value of a calibration curve at each concentration, in one call.
     *
     * @param curve the curve code
     * @param p the parameters of the curve
     * @param x the concentrations, each above zero
     * @return the responses, one for each concentration
     * @throws OptimSmallException when an input is invalid
     */
    public static double[] curveValueBatch(int curve, double[] p, double[] x) {
        return curveBatch("curve_value_batch", curve, p, x);
    }

    /**
     * Returns the concentration of a calibration curve for each response, in one call.
     *
     * @param curve the curve code
     * @param p the parameters of the curve
     * @param y the responses
     * @return the concentrations, one for each response
     * @throws OptimSmallException when an input is invalid
     */
    public static double[] curveInverseBatch(int curve, double[] p, double[] y) {
        return curveBatch("curve_inverse_batch", curve, p, y);
    }

    /**
     * Returns the value of a calibration curve and its derivatives with respect to the parameters.
     *
     * @param curve the curve code
     * @param p the parameters of the curve
     * @param x the concentration, above zero
     * @return the value and the derivatives
     * @throws OptimSmallException when an input is invalid
     */
    public static CurveGradient curveGradient(int curve, double[] p, double x) {
        return curveGradient(false, curve, p, x);
    }

    /**
     * Returns the value of a calibration curve and its derivatives (f32 form).
     *
     * @param curve the curve code
     * @param p the parameters of the curve
     * @param x the concentration, above zero
     * @return the value and the derivatives
     * @throws OptimSmallException when an input is invalid
     */
    public static CurveGradient curveGradient(int curve, float[] p, float x) {
        return curveGradient(true, curve, toD(p), x);
    }

    private static CurveGradient curveGradient(boolean f32, int curve, double[] p, double x) {
        try (Call c = new Call(f32)) {
            MemorySegment g = c.out(p.length);
            MemorySegment v = c.out(1);
            c.run("curve_gradient", curve, c.in(p), (long) p.length, c.num(x), g, (long) p.length, v);
            return new CurveGradient(c.value(v, 0), c.read(g, p.length));
        }
    }

    /**
     * Returns start parameters for a fit of a calibration curve to readings.
     *
     * @param curve the curve code
     * @param x the concentrations
     * @param y the responses
     * @return the start parameters
     * @throws OptimSmallException when an input is invalid or the data have no curve
     */
    public static double[] curveStart(int curve, double[] x, double[] y) {
        return curveStart(false, curve, x, y);
    }

    /**
     * Returns start parameters for a fit of a calibration curve to readings (f32 form).
     *
     * @param curve the curve code
     * @param x the concentrations
     * @param y the responses
     * @return the start parameters
     * @throws OptimSmallException when an input is invalid or the data have no curve
     */
    public static float[] curveStart(int curve, float[] x, float[] y) {
        double[] t = curveStart(true, curve, toD(x), toD(y));
        float[] r = new float[t.length];
        fromD(t, r);
        return r;
    }

    private static double[] curveStart(boolean f32, int curve, double[] x, double[] y) {
        int n = curve == LOGISTIC4 ? 4 : curve == LOGISTIC5 ? 5 : 2;
        try (Call c = new Call(f32)) {
            MemorySegment p = c.out(n);
            c.run("curve_start", curve, c.in(x), (long) x.length, c.in(y), (long) y.length, p, (long) n);
            return c.read(p, n);
        }
    }

    /**
     * Fits a calibration curve to readings by weighted least squares.
     *
     * @param curve the curve code
     * @param x the concentrations
     * @param y the responses
     * @param weights the weights, one for each reading, 1 / s squared
     * @param p the start parameters; they hold the fitted parameters after the call
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static Minimum curveFit(int curve, double[] x, double[] y, double[] weights, double[] p, Options o) {
        return curveFit(false, curve, x, y, weights, p, o);
    }

    /**
     * Fits a calibration curve to readings by weighted least squares (f32 form).
     *
     * @param curve the curve code
     * @param x the concentrations
     * @param y the responses
     * @param weights the weights, one for each reading, 1 / s squared
     * @param p the start parameters; they hold the fitted parameters after the call
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static Minimum curveFit(int curve, float[] x, float[] y, float[] weights, float[] p, Options o) {
        double[] t = toD(p);
        try {
            return curveFit(true, curve, toD(x), toD(y), toD(weights), t, o);
        } finally {
            fromD(t, p);
        }
    }

    private static Minimum curveFit(boolean f32, int curve, double[] x, double[] y, double[] weights, double[] p,
                                    Options o) {
        try (Call c = new Call(f32)) {
            long wl = curveWorkLen(curve, x.length);
            MemorySegment work = c.out(wl);
            MemorySegment out = c.bytes(24);
            MemorySegment opt = c.options(o);
            c.run("curve_fit", curve, c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(weights),
                (long) weights.length, c.inout(p), (long) p.length, opt, work, wl, out);
            return minimum(c, out);
        }
    }

    /**
     * Returns the covariance matrix of the parameters of a fitted calibration curve.
     *
     * @param curve the curve code
     * @param x the concentrations of the fit
     * @param weights the weights of the fit
     * @param p the fitted parameters
     * @param cost the value of the fit, half the weighted sum of squares
     * @return the covariance matrix, row by row
     * @throws OptimSmallException when an input is invalid
     */
    public static double[] curveCovariance(int curve, double[] x, double[] weights, double[] p, double cost) {
        return curveCovariance(false, curve, x, weights, p, cost);
    }

    /**
     * Returns the covariance matrix of the parameters of a fitted calibration curve (f32 form).
     *
     * @param curve the curve code
     * @param x the concentrations of the fit
     * @param weights the weights of the fit
     * @param p the fitted parameters
     * @param cost the value of the fit, half the weighted sum of squares
     * @return the covariance matrix, row by row
     * @throws OptimSmallException when an input is invalid
     */
    public static float[] curveCovariance(int curve, float[] x, float[] weights, float[] p, float cost) {
        double[] t = curveCovariance(true, curve, toD(x), toD(weights), toD(p), cost);
        float[] r = new float[t.length];
        fromD(t, r);
        return r;
    }

    private static double[] curveCovariance(boolean f32, int curve, double[] x, double[] weights, double[] p,
                                            double cost) {
        int n = p.length;
        try (Call c = new Call(f32)) {
            MemorySegment cov = c.out((long) n * n);
            long wl = curveWorkLen(curve, x.length);
            MemorySegment work = c.out(wl);
            c.run("curve_covariance", curve, c.in(x), (long) x.length, c.in(weights), (long) weights.length,
                c.in(p), (long) n, c.num(cost), cov, (long) n * n, work, wl);
            return c.read(cov, n * n);
        }
    }

    /**
     * Returns the value of a calibration curve with its standard uncertainty.
     *
     * @param curve the curve code
     * @param p the fitted parameters
     * @param cov the covariance matrix of the parameters, row by row
     * @param x the concentration
     * @return the value and its standard uncertainty
     * @throws OptimSmallException when an input is invalid
     */
    public static Estimate curveValueU(int curve, double[] p, double[] cov, double x) {
        return curvePair(false, "curve_value_u", curve, p, cov, new Double[] {x});
    }

    /**
     * Returns the value of a calibration curve with its standard uncertainty (f32 form).
     *
     * @param curve the curve code
     * @param p the fitted parameters
     * @param cov the covariance matrix of the parameters, row by row
     * @param x the concentration
     * @return the value and its standard uncertainty
     * @throws OptimSmallException when an input is invalid
     */
    public static Estimate curveValueU(int curve, float[] p, float[] cov, float x) {
        return curvePair(true, "curve_value_u", curve, toD(p), toD(cov), new Double[] {(double) x});
    }

    /**
     * Returns the concentration that gives a response.
     *
     * @param curve the curve code
     * @param p the parameters of the curve
     * @param y the response, inside the two plateaus
     * @return the concentration
     * @throws OptimSmallException when an input is invalid or the response is on a plateau
     */
    public static double curveInverse(int curve, double[] p, double y) {
        return curveScalar(false, "curve_inverse", curve, p, y);
    }

    /**
     * Returns the concentration that gives a response (f32 form).
     *
     * @param curve the curve code
     * @param p the parameters of the curve
     * @param y the response, inside the two plateaus
     * @return the concentration
     * @throws OptimSmallException when an input is invalid or the response is on a plateau
     */
    public static float curveInverse(int curve, float[] p, float y) {
        return (float) curveScalar(true, "curve_inverse", curve, toD(p), (double) y);
    }

    /**
     * Returns the concentration that gives a response, with its standard uncertainty.
     *
     * @param curve the curve code
     * @param p the fitted parameters
     * @param cov the covariance matrix of the parameters, row by row
     * @param y the response
     * @param sigmaY the standard uncertainty of the response
     * @return the concentration and its standard uncertainty
     * @throws OptimSmallException when an input is invalid or the response is on a plateau
     */
    public static Estimate curveInverseU(int curve, double[] p, double[] cov, double y, double sigmaY) {
        return curvePair(false, "curve_inverse_u", curve, p, cov, new Double[] {y, sigmaY});
    }

    /**
     * Returns the concentration that gives a response, with its standard uncertainty (f32 form).
     *
     * @param curve the curve code
     * @param p the fitted parameters
     * @param cov the covariance matrix of the parameters, row by row
     * @param y the response
     * @param sigmaY the standard uncertainty of the response
     * @return the concentration and its standard uncertainty
     * @throws OptimSmallException when an input is invalid or the response is on a plateau
     */
    public static Estimate curveInverseU(int curve, float[] p, float[] cov, float y, float sigmaY) {
        return curvePair(true, "curve_inverse_u", curve, toD(p), toD(cov), new Double[] {(double) y, (double) sigmaY});
    }

    /**
     * Returns the concentration at half of the response.
     *
     * @param curve the curve code
     * @param p the parameters of the curve
     * @return the concentration at half response
     * @throws OptimSmallException when an input is invalid
     */
    public static double curveHalfResponse(int curve, double[] p) {
        return curveScalar(false, "curve_half_response", curve, p, null);
    }

    /**
     * Returns the concentration at half of the response (f32 form).
     *
     * @param curve the curve code
     * @param p the parameters of the curve
     * @return the concentration at half response
     * @throws OptimSmallException when an input is invalid
     */
    public static float curveHalfResponse(int curve, float[] p) {
        return (float) curveScalar(true, "curve_half_response", curve, toD(p), null);
    }

    /**
     * Returns the concentration at half of the response, with its standard uncertainty.
     *
     * @param curve the curve code
     * @param p the fitted parameters
     * @param cov the covariance matrix of the parameters, row by row
     * @return the concentration and its standard uncertainty
     * @throws OptimSmallException when an input is invalid
     */
    public static Estimate curveHalfResponseU(int curve, double[] p, double[] cov) {
        return curvePair(false, "curve_half_response_u", curve, p, cov, new Double[0]);
    }

    /**
     * Returns the concentration at half of the response, with its standard uncertainty (f32 form).
     *
     * @param curve the curve code
     * @param p the fitted parameters
     * @param cov the covariance matrix of the parameters, row by row
     * @return the concentration and its standard uncertainty
     * @throws OptimSmallException when an input is invalid
     */
    public static Estimate curveHalfResponseU(int curve, float[] p, float[] cov) {
        return curvePair(true, "curve_half_response_u", curve, toD(p), toD(cov), new Double[0]);
    }

    // ---- version and options

    /**
     * Returns the version of the C library.
     *
     * @return the version text
     */
    public static String version() {
        MemorySegment p = (MemorySegment) Native.invoke("rm_optimsmall_version", ValueLayout.ADDRESS);
        return p.reinterpret(64).getString(0);
    }

    private static Options defaults(boolean f32) {
        try (Call c = new Call(f32)) {
            MemorySegment s = c.bytes(48);
            c.run("options_default", s);
            return c.readOptions(s);
        }
    }

    /**
     * Returns the default options of the f64 form.
     *
     * @return the options
     */
    public static Options optionsDefault() {
        return defaults(false);
    }

    /**
     * Returns the default options of the f32 form.
     *
     * @return the options
     */
    public static Options optionsDefaultF32() {
        return defaults(true);
    }

    // ---- one-dimensional searches

    private static Scalar scalar(String name, boolean f32, Fn1 f, double a, double b, Options o) {
        try (Call c = new Call(f32)) {
            MemorySegment out = c.bytes(48);
            c.run(name, c.stub1(f), MemorySegment.NULL, c.num(a), c.num(b), c.options(o), out);
            int s = c.size();
            return new Scalar(c.value(out, 0), c.value(out, 1), c.value(out, 2), c.value(out, 3),
                out.get(ValueLayout.JAVA_INT, 4L * s), out.get(ValueLayout.JAVA_INT, 4L * s + 4), stop(out, 4L * s + 8));
        }
    }

    private static Bracket bracket(boolean f32, Fn1 f, double a, double b, Options o) {
        try (Call c = new Call(f32)) {
            MemorySegment out = c.bytes(64);
            c.run("bracket_min", c.stub1(f), MemorySegment.NULL, c.num(a), c.num(b), c.options(o), out);
            return new Bracket(c.value(out, 0), c.value(out, 1), c.value(out, 2), c.value(out, 3),
                c.value(out, 4), c.value(out, 5), out.get(ValueLayout.JAVA_INT, 6L * c.size()));
        }
    }

    /**
     * Minimizes a function on an interval by golden-section search.
     *
     * @param f the function
     * @param a one end of the interval
     * @param b the other end of the interval
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static Scalar golden(Fn1 f, double a, double b, Options o) {
        return scalar("golden", false, f, a, b, o);
    }

    /**
     * Minimizes a function on an interval by golden-section search (f32 form).
     *
     * @param f the function
     * @param a one end of the interval
     * @param b the other end of the interval
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static Scalar golden(Fn1F32 f, float a, float b, Options o) {
        return scalar("golden", true, w(f), a, b, o);
    }

    /**
     * Minimizes a function on an interval by the method of Brent.
     *
     * @param f the function
     * @param a one end of the interval
     * @param b the other end of the interval
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static Scalar brentMin(Fn1 f, double a, double b, Options o) {
        return scalar("brent_min", false, f, a, b, o);
    }

    /**
     * Minimizes a function on an interval by the method of Brent (f32 form).
     *
     * @param f the function
     * @param a one end of the interval
     * @param b the other end of the interval
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static Scalar brentMin(Fn1F32 f, float a, float b, Options o) {
        return scalar("brent_min", true, w(f), a, b, o);
    }

    /**
     * Finds a downhill bracket that holds a minimum.
     *
     * @param f the function
     * @param a the first start point
     * @param b the second start point
     * @param o the options
     * @return the bracket
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static Bracket bracketMin(Fn1 f, double a, double b, Options o) {
        return bracket(false, f, a, b, o);
    }

    /**
     * Finds a downhill bracket that holds a minimum (f32 form).
     *
     * @param f the function
     * @param a the first start point
     * @param b the second start point
     * @param o the options
     * @return the bracket
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static Bracket bracketMin(Fn1F32 f, float a, float b, Options o) {
        return bracket(true, w(f), a, b, o);
    }

    // ---- Cholesky and covariance

    private static void choleskyFactor(boolean f32, double[] a, int n) {
        try (Call c = new Call(f32)) {
            c.run("cholesky_factor", c.inout(a), (long) a.length, (long) n);
        }
    }

    private static void choleskySolve(boolean f32, double[] l, int n, double[] b) {
        try (Call c = new Call(f32)) {
            c.run("cholesky_solve", c.in(l), (long) l.length, (long) n, c.inout(b), (long) b.length);
        }
    }

    private static double choleskyLogdet(boolean f32, double[] l, int n) {
        try (Call c = new Call(f32)) {
            MemorySegment out = c.out(1);
            c.run("cholesky_logdet", c.in(l), (long) l.length, (long) n, out);
            return c.value(out, 0);
        }
    }

    private static double[] matrixOut(boolean f32, String name, double[] a, int n) {
        try (Call c = new Call(f32)) {
            MemorySegment out = c.out((long) n * n);
            c.run(name, c.in(a), (long) a.length, (long) n, out, (long) n * n);
            return c.read(out, n * n);
        }
    }

    private static void rank1(boolean f32, double[] l, int n, double[] v) {
        try (Call c = new Call(f32)) {
            c.run("cholesky_rank1_update", c.inout(l), (long) l.length, (long) n, c.inout(v), (long) v.length);
        }
    }

    private static double[] covariance(boolean f32, double[] jac, int m, int n, Double cost) {
        try (Call c = new Call(f32)) {
            MemorySegment cov = c.out((long) n * n);
            MemorySegment work = c.out((long) n * n + n);
            if (cost == null) {
                c.run("covariance_unscaled", c.in(jac), (long) jac.length, (long) m, (long) n, cov,
                    (long) n * n, work, (long) n * n + n);
            } else {
                c.run("covariance", c.in(jac), (long) jac.length, (long) m, (long) n, c.num(cost), cov,
                    (long) n * n, work, (long) n * n + n);
            }
            return c.read(cov, n * n);
        }
    }

    private static NnlsResult nnlsCall(boolean f32, String name, double[] a, int m, int n, double[] b,
                                       double[][] extra, Double total) {
        try (Call c = new Call(f32)) {
            int rows = total == null ? m : m + 1;
            long workLen = n < 1 || n > 64 || m < 0 ? 0L : (Long) Native.invoke("rm_optimsmall_nnls_work_len",
                ValueLayout.JAVA_LONG, (long) rows, (long) n);
            MemorySegment x = c.out(Math.max(0, n));
            MemorySegment work = c.out(workLen);
            MemorySegment r = c.out(1);
            MemorySegment it = c.bytes(4);
            MemorySegment free = c.bytes(8);
            java.util.List<Object> args = new java.util.ArrayList<>();
            args.add(c.in(a));
            args.add((long) a.length);
            args.add((long) m);
            args.add((long) n);
            args.add(c.in(b));
            args.add((long) b.length);
            for (double[] e : extra) {
                args.add(c.in(e));
                args.add((long) e.length);
            }
            if (total != null) {
                args.add(c.num(total));
            }
            args.add(x);
            args.add((long) Math.max(0, n));
            args.add(work);
            args.add(workLen);
            args.add(r);
            args.add(it);
            args.add(free);
            c.run(name, args.toArray());
            return new NnlsResult(c.read(x, Math.max(0, n)), c.value(r, 0), it.get(ValueLayout.JAVA_INT, 0),
                (int) free.get(ValueLayout.JAVA_LONG, 0));
        }
    }

    private static NnlsResultF32 nnlsF32(String name, float[] a, int m, int n, float[] b, double[][] extra,
                                         Double total) {
        NnlsResult r = nnlsCall(true, name, toD(a), m, n, toD(b), extra, total);
        float[] x = new float[r.x().length];
        fromD(r.x(), x);
        return new NnlsResultF32(x, (float) r.residualNorm(), r.iterations(), r.freeCount());
    }

    private static double[] nnlsCov(boolean f32, double[] a, int m, int n, double[] x, double residualNorm) {
        try (Call c = new Call(f32)) {
            int size = n < 1 || n > 64 ? 0 : n * n;
            MemorySegment cov = c.out(size);
            MemorySegment work = c.out(2L * size);
            c.run("nnls_covariance", c.in(a), (long) a.length, (long) m, (long) n, c.in(x), (long) x.length,
                c.num(residualNorm), cov, (long) size, work, 2L * size);
            return c.read(cov, size);
        }
    }

    /**
     * Returns the covariance of the free unknowns of a non-negative fit; an unknown at 0 gives zeros.
     *
     * @param a the matrix, m by n, row by row
     * @param m the number of rows
     * @param n the number of unknowns, 1 to 64
     * @param x the unknowns of the fit
     * @param residualNorm the residual norm of the fit
     * @return the covariance, n by n, row by row
     * @throws OptimSmallException when an input is invalid or the free columns are dependent
     */
    public static double[] nnlsCovariance(double[] a, int m, int n, double[] x, double residualNorm) {
        return nnlsCov(false, a, m, n, x, residualNorm);
    }

    /**
     * Returns the covariance of the free unknowns of a non-negative fit (f32 form).
     *
     * @param a the matrix, m by n, row by row
     * @param m the number of rows
     * @param n the number of unknowns, 1 to 64
     * @param x the unknowns of the fit
     * @param residualNorm the residual norm of the fit
     * @return the covariance, n by n, row by row
     * @throws OptimSmallException when an input is invalid or the free columns are dependent
     */
    public static float[] nnlsCovariance(float[] a, int m, int n, float[] x, float residualNorm) {
        float[] r = new float[n < 1 || n > 64 ? 0 : n * n];
        fromD(nnlsCov(true, toD(a), m, n, toD(x), residualNorm), r);
        return r;
    }

    /**
     * Solves least squares with every unknown at least 0.
     *
     * @param a the matrix, m by n, row by row
     * @param m the number of rows
     * @param n the number of unknowns, 1 to 64
     * @param b the m measured values
     * @return the unknowns and the residual norm
     * @throws OptimSmallException when an input is invalid
     */
    public static NnlsResult nnls(double[] a, int m, int n, double[] b) {
        return nnlsCall(false, "nnls", a, m, n, b, new double[][] {}, null);
    }

    /**
     * Solves least squares with every unknown at least 0. (f32 form)
     *
     * @param a the matrix, m by n, row by row
     * @param m the number of rows
     * @param n the number of unknowns, 1 to 64
     * @param b the m measured values
     * @return the unknowns and the residual norm
     * @throws OptimSmallException when an input is invalid
     */
    public static NnlsResultF32 nnls(float[] a, int m, int n, float[] b) {
        return nnlsF32("nnls", a, m, n, b, new double[][] {}, null);
    }

    /**
     * Solves non-negative least squares with the error sigma of each row.
     *
     * @param a the matrix, m by n, row by row
     * @param m the number of rows
     * @param n the number of unknowns, 1 to 64
     * @param b the m measured values
     * @param sigma the sigma values, one per row
     * @return the unknowns and the residual norm
     * @throws OptimSmallException when an input is invalid
     */
    public static NnlsResult nnlsWeighted(double[] a, int m, int n, double[] b, double[] sigma) {
        return nnlsCall(false, "nnls_weighted", a, m, n, b, new double[][] {sigma}, null);
    }

    /**
     * Solves non-negative least squares with the error sigma of each row. (f32 form)
     *
     * @param a the matrix, m by n, row by row
     * @param m the number of rows
     * @param n the number of unknowns, 1 to 64
     * @param b the m measured values
     * @param sigma the sigma values, one per row
     * @return the unknowns and the residual norm
     * @throws OptimSmallException when an input is invalid
     */
    public static NnlsResultF32 nnlsWeighted(float[] a, int m, int n, float[] b, float[] sigma) {
        return nnlsF32("nnls_weighted", a, m, n, b, new double[][] {toD(sigma)}, null);
    }

    /**
     * Solves least squares with a lower and an upper bound on each unknown.
     *
     * @param a the matrix, m by n, row by row
     * @param m the number of rows
     * @param n the number of unknowns, 1 to 64
     * @param b the m measured values
     * @param lower the lower values, one per unknown
     * @param upper the upper values, one per unknown
     * @return the unknowns and the residual norm
     * @throws OptimSmallException when an input is invalid
     */
    public static NnlsResult boundedLeastSquares(double[] a, int m, int n, double[] b, double[] lower, double[] upper) {
        return nnlsCall(false, "bounded_least_squares", a, m, n, b, new double[][] {lower, upper}, null);
    }

    /**
     * Solves least squares with a lower and an upper bound on each unknown. (f32 form)
     *
     * @param a the matrix, m by n, row by row
     * @param m the number of rows
     * @param n the number of unknowns, 1 to 64
     * @param b the m measured values
     * @param lower the lower values, one per unknown
     * @param upper the upper values, one per unknown
     * @return the unknowns and the residual norm
     * @throws OptimSmallException when an input is invalid
     */
    public static NnlsResultF32 boundedLeastSquares(float[] a, int m, int n, float[] b, float[] lower, float[] upper) {
        return nnlsF32("bounded_least_squares", a, m, n, b, new double[][] {toD(lower), toD(upper)}, null);
    }

    /**
     * Solves non-negative least squares with the sum of the unknowns held at total.
     *
     * @param a the matrix, m by n, row by row
     * @param m the number of rows
     * @param n the number of unknowns, 1 to 64
     * @param b the m measured values
     * @param total the wanted sum of the unknowns
     * @return the unknowns and the residual norm
     * @throws OptimSmallException when an input is invalid
     */
    public static NnlsResult nnlsWithSumConstraint(double[] a, int m, int n, double[] b, double total) {
        return nnlsCall(false, "nnls_with_sum_constraint", a, m, n, b, new double[][] {}, total);
    }

    /**
     * Solves non-negative least squares with the sum of the unknowns held at total. (f32 form)
     *
     * @param a the matrix, m by n, row by row
     * @param m the number of rows
     * @param n the number of unknowns, 1 to 64
     * @param b the m measured values
     * @param total the wanted sum of the unknowns
     * @return the unknowns and the residual norm
     * @throws OptimSmallException when an input is invalid
     */
    public static NnlsResultF32 nnlsWithSumConstraint(float[] a, int m, int n, float[] b, float total) {
        return nnlsF32("nnls_with_sum_constraint", a, m, n, b, new double[][] {}, (double) total);
    }

    private static double[] vectorOut(boolean f32, String name, double[] cov, int n, int count) {
        try (Call c = new Call(f32)) {
            MemorySegment out = c.out(count);
            c.run(name, c.in(cov), (long) cov.length, (long) n, out, (long) count);
            return c.read(out, count);
        }
    }

    /**
     * Replaces the lower triangle of a symmetric matrix with its Cholesky factor.
     *
     * @param a the matrix, row by row, n by n; it is changed in place
     * @param n the size of the matrix
     * @throws OptimSmallException when an input is invalid or the matrix is not positive definite
     */
    public static void choleskyFactor(double[] a, int n) {
        choleskyFactor(false, a, n);
    }

    /**
     * Replaces the lower triangle of a symmetric matrix with its Cholesky factor (f32 form).
     *
     * @param a the matrix, row by row, n by n; it is changed in place
     * @param n the size of the matrix
     * @throws OptimSmallException when an input is invalid or the matrix is not positive definite
     */
    public static void choleskyFactor(float[] a, int n) {
        double[] t = toD(a);
        try {
            choleskyFactor(true, t, n);
        } finally {
            fromD(t, a);
        }
    }

    /**
     * Solves a system with a Cholesky factor. The answer replaces b.
     *
     * @param l the Cholesky factor, n by n
     * @param n the size of the matrix
     * @param b the right side; it is changed in place
     * @throws OptimSmallException when an input is invalid
     */
    public static void choleskySolve(double[] l, int n, double[] b) {
        choleskySolve(false, l, n, b);
    }

    /**
     * Solves a system with a Cholesky factor (f32 form). The answer replaces b.
     *
     * @param l the Cholesky factor, n by n
     * @param n the size of the matrix
     * @param b the right side; it is changed in place
     * @throws OptimSmallException when an input is invalid
     */
    public static void choleskySolve(float[] l, int n, float[] b) {
        double[] t = toD(b);
        try {
            choleskySolve(true, toD(l), n, t);
        } finally {
            fromD(t, b);
        }
    }

    /**
     * Returns the logarithm of the determinant from a Cholesky factor.
     *
     * @param l the Cholesky factor, n by n
     * @param n the size of the matrix
     * @return the log determinant of the matrix
     * @throws OptimSmallException when an input is invalid
     */
    public static double choleskyLogdet(double[] l, int n) {
        return choleskyLogdet(false, l, n);
    }

    /**
     * Returns the logarithm of the determinant from a Cholesky factor (f32 form).
     *
     * @param l the Cholesky factor, n by n
     * @param n the size of the matrix
     * @return the log determinant of the matrix
     * @throws OptimSmallException when an input is invalid
     */
    public static float choleskyLogdet(float[] l, int n) {
        return (float) choleskyLogdet(true, toD(l), n);
    }

    /**
     * Returns the inverse of a matrix from its Cholesky factor.
     *
     * @param l the Cholesky factor, n by n
     * @param n the size of the matrix
     * @return the inverse, row by row
     * @throws OptimSmallException when an input is invalid
     */
    public static double[] choleskyInverse(double[] l, int n) {
        return matrixOut(false, "cholesky_inverse", l, n);
    }

    /**
     * Returns the inverse of a matrix from its Cholesky factor (f32 form).
     *
     * @param l the Cholesky factor, n by n
     * @param n the size of the matrix
     * @return the inverse, row by row
     * @throws OptimSmallException when an input is invalid
     */
    public static float[] choleskyInverse(float[] l, int n) {
        float[] r = new float[n * n];
        fromD(matrixOut(true, "cholesky_inverse", toD(l), n), r);
        return r;
    }

    /**
     * Updates a Cholesky factor for the matrix plus v times v transposed.
     *
     * @param l the Cholesky factor, n by n; it is changed in place
     * @param n the size of the matrix
     * @param v the vector; the library uses it as work space and changes it
     * @throws OptimSmallException when an input is invalid
     */
    public static void choleskyRank1Update(double[] l, int n, double[] v) {
        rank1(false, l, n, v);
    }

    /**
     * Updates a Cholesky factor for the matrix plus v times v transposed (f32 form).
     *
     * @param l the Cholesky factor, n by n; it is changed in place
     * @param n the size of the matrix
     * @param v the vector; the library uses it as work space and changes it
     * @throws OptimSmallException when an input is invalid
     */
    public static void choleskyRank1Update(float[] l, int n, float[] v) {
        double[] tl = toD(l);
        double[] tv = toD(v);
        try {
            rank1(true, tl, n, tv);
        } finally {
            fromD(tl, l);
            fromD(tv, v);
        }
    }

    /**
     * Returns the covariance of the fitted parameters, scaled by the cost.
     *
     * @param jac the Jacobian, m by n, row by row
     * @param m the number of residuals
     * @param n the number of parameters
     * @param cost the cost at the solution
     * @return the covariance, n by n, row by row
     * @throws OptimSmallException when an input is invalid or the matrix is not positive definite
     */
    public static double[] covariance(double[] jac, int m, int n, double cost) {
        return covariance(false, jac, m, n, cost);
    }

    /**
     * Returns the covariance of the fitted parameters, scaled by the cost (f32 form).
     *
     * @param jac the Jacobian, m by n, row by row
     * @param m the number of residuals
     * @param n the number of parameters
     * @param cost the cost at the solution
     * @return the covariance, n by n, row by row
     * @throws OptimSmallException when an input is invalid or the matrix is not positive definite
     */
    public static float[] covariance(float[] jac, int m, int n, float cost) {
        float[] r = new float[n * n];
        fromD(covariance(true, toD(jac), m, n, (double) cost), r);
        return r;
    }

    /**
     * Returns the covariance of the fitted parameters when the residual deviation is known.
     *
     * @param jac the Jacobian, m by n, row by row
     * @param m the number of residuals
     * @param n the number of parameters
     * @return the covariance, n by n, row by row
     * @throws OptimSmallException when an input is invalid or the matrix is not positive definite
     */
    public static double[] covarianceUnscaled(double[] jac, int m, int n) {
        return covariance(false, jac, m, n, null);
    }

    /**
     * Returns the covariance of the fitted parameters when the residual deviation is known (f32 form).
     *
     * @param jac the Jacobian, m by n, row by row
     * @param m the number of residuals
     * @param n the number of parameters
     * @return the covariance, n by n, row by row
     * @throws OptimSmallException when an input is invalid or the matrix is not positive definite
     */
    public static float[] covarianceUnscaled(float[] jac, int m, int n) {
        float[] r = new float[n * n];
        fromD(covariance(true, toD(jac), m, n, null), r);
        return r;
    }

    /**
     * Returns the standard errors from a covariance matrix.
     *
     * @param cov the covariance, n by n
     * @param n the number of parameters
     * @return the n standard errors
     * @throws OptimSmallException when an input is invalid
     */
    public static double[] standardErrors(double[] cov, int n) {
        return vectorOut(false, "standard_errors", cov, n, n);
    }

    /**
     * Returns the standard errors from a covariance matrix (f32 form).
     *
     * @param cov the covariance, n by n
     * @param n the number of parameters
     * @return the n standard errors
     * @throws OptimSmallException when an input is invalid
     */
    public static float[] standardErrors(float[] cov, int n) {
        float[] r = new float[n];
        fromD(vectorOut(true, "standard_errors", toD(cov), n, n), r);
        return r;
    }

    /**
     * Returns the correlation matrix from a covariance matrix.
     *
     * @param cov the covariance, n by n
     * @param n the number of parameters
     * @return the correlation, n by n, row by row
     * @throws OptimSmallException when an input is invalid
     */
    public static double[] correlation(double[] cov, int n) {
        return vectorOut(false, "correlation", cov, n, n * n);
    }

    /**
     * Returns the correlation matrix from a covariance matrix (f32 form).
     *
     * @param cov the covariance, n by n
     * @param n the number of parameters
     * @return the correlation, n by n, row by row
     * @throws OptimSmallException when an input is invalid
     */
    public static float[] correlation(float[] cov, int n) {
        float[] r = new float[n * n];
        fromD(vectorOut(true, "correlation", toD(cov), n, n * n), r);
        return r;
    }

    // ---- derivatives

    private static Evaluated gradient(String name, boolean f32, FnN f, double[] x) {
        try (Call c = new Call(f32)) {
            MemorySegment g = c.out(x.length);
            MemorySegment ev = c.bytes(8);
            c.run(name, c.stubN(f), MemorySegment.NULL, c.inout(x), (long) x.length, g, (long) x.length, ev);
            return new Evaluated(c.read(g, x.length), ev.get(ValueLayout.JAVA_INT, 0));
        }
    }

    private static Evaluated hessian(boolean f32, FnN f, double[] x) {
        try (Call c = new Call(f32)) {
            int n = x.length;
            MemorySegment h = c.out((long) n * n);
            MemorySegment ev = c.bytes(8);
            c.run("hessian_fd", c.stubN(f), MemorySegment.NULL, c.inout(x), (long) n, h, (long) n * n, ev);
            return new Evaluated(c.read(h, n * n), ev.get(ValueLayout.JAVA_INT, 0));
        }
    }

    private static Evaluated jacobian(boolean f32, FnVec f, double[] x, double[] r0) {
        try (Call c = new Call(f32)) {
            int m = r0.length;
            int n = x.length;
            MemorySegment jac = c.out((long) m * n);
            MemorySegment work = c.out(m);
            MemorySegment ev = c.bytes(8);
            c.run("jacobian_fd", c.stubVec(f), MemorySegment.NULL, c.inout(x), (long) n, c.in(r0), (long) m,
                jac, (long) m * n, work, (long) m, ev);
            return new Evaluated(c.read(jac, m * n), ev.get(ValueLayout.JAVA_INT, 0));
        }
    }

    private static Derivative derivative(boolean f32, Fn1 f, double x) {
        try (Call c = new Call(f32)) {
            MemorySegment out = c.out(1);
            MemorySegment ev = c.bytes(8);
            c.run("derivative_richardson", c.stub1(f), MemorySegment.NULL, c.num(x), out, ev);
            return new Derivative(c.value(out, 0), ev.get(ValueLayout.JAVA_INT, 0));
        }
    }

    private static float[] floats(Evaluated e) {
        float[] r = new float[e.values().length];
        fromD(e.values(), r);
        return r;
    }

    /**
     * Estimates the gradient by finite differences.
     *
     * @param f the function
     * @param x the point; the library may change it and restores it
     * @return the gradient and the number of evaluations
     * @throws OptimSmallException when an input is invalid
     */
    public static Evaluated gradientFd(FnN f, double[] x) {
        return gradient("gradient_fd", false, f, x);
    }

    /**
     * Estimates the gradient by finite differences (f32 form).
     *
     * @param f the function
     * @param x the point; the library may change it and restores it
     * @return the gradient and the number of evaluations
     * @throws OptimSmallException when an input is invalid
     */
    public static Evaluated gradientFd(FnNF32 f, float[] x) {
        double[] t = toD(x);
        try {
            return gradient("gradient_fd", true, w(f), t);
        } finally {
            fromD(t, x);
        }
    }

    /**
     * Estimates the gradient by Richardson extrapolation.
     *
     * @param f the function
     * @param x the point; the library may change it and restores it
     * @return the gradient and the number of evaluations
     * @throws OptimSmallException when an input is invalid
     */
    public static Evaluated gradientRichardson(FnN f, double[] x) {
        return gradient("gradient_richardson", false, f, x);
    }

    /**
     * Estimates the gradient by Richardson extrapolation (f32 form).
     *
     * @param f the function
     * @param x the point; the library may change it and restores it
     * @return the gradient and the number of evaluations
     * @throws OptimSmallException when an input is invalid
     */
    public static Evaluated gradientRichardson(FnNF32 f, float[] x) {
        double[] t = toD(x);
        try {
            return gradient("gradient_richardson", true, w(f), t);
        } finally {
            fromD(t, x);
        }
    }

    /**
     * Estimates the derivative of a function of one number by Richardson extrapolation.
     *
     * @param f the function
     * @param x the point
     * @return the derivative and the number of evaluations
     * @throws OptimSmallException when an input is invalid
     */
    public static Derivative derivativeRichardson(Fn1 f, double x) {
        return derivative(false, f, x);
    }

    /**
     * Estimates the derivative of a function of one number by Richardson extrapolation (f32 form).
     *
     * @param f the function
     * @param x the point
     * @return the derivative and the number of evaluations
     * @throws OptimSmallException when an input is invalid
     */
    public static Derivative derivativeRichardson(Fn1F32 f, float x) {
        return derivative(true, w(f), x);
    }

    /**
     * Estimates the Hessian by finite differences.
     *
     * @param f the function
     * @param x the point; the library may change it and restores it
     * @return the Hessian, n by n, row by row, and the number of evaluations
     * @throws OptimSmallException when an input is invalid
     */
    public static Evaluated hessianFd(FnN f, double[] x) {
        return hessian(false, f, x);
    }

    /**
     * Estimates the Hessian by finite differences (f32 form).
     *
     * @param f the function
     * @param x the point; the library may change it and restores it
     * @return the Hessian, n by n, row by row, and the number of evaluations
     * @throws OptimSmallException when an input is invalid
     */
    public static Evaluated hessianFd(FnNF32 f, float[] x) {
        double[] t = toD(x);
        try {
            return hessian(true, w(f), t);
        } finally {
            fromD(t, x);
        }
    }

    /**
     * Estimates the Jacobian of a vector function by finite differences.
     *
     * @param f the function; it fills m residuals
     * @param x the point; the library may change it and restores it
     * @param r0 the residuals at x, m entries
     * @return the Jacobian, m by n, row by row, and the number of evaluations
     * @throws OptimSmallException when an input is invalid
     */
    public static Evaluated jacobianFd(FnVec f, double[] x, double[] r0) {
        return jacobian(false, f, x, r0);
    }

    /**
     * Estimates the Jacobian of a vector function by finite differences (f32 form).
     *
     * @param f the function; it fills m residuals
     * @param x the point; the library may change it and restores it
     * @param r0 the residuals at x, m entries
     * @return the Jacobian, m by n, row by row, and the number of evaluations
     * @throws OptimSmallException when an input is invalid
     */
    public static Evaluated jacobianFd(FnVecF32 f, float[] x, float[] r0) {
        double[] t = toD(x);
        try {
            return jacobian(true, w(f), t, toD(r0));
        } finally {
            fromD(t, x);
        }
    }

    // ---- searches in more than one dimension

    private static Minimum search(String base, boolean f32, FnN f, double[] x, double[] lower, double[] upper,
                                  Options o) {
        try (Call c = new Call(f32)) {
            int n = x.length;
            String workName = base.equals("powell") ? "powell_work_len" : "nelder_mead_work_len";
            long wl = len(workName, n);
            MemorySegment work = c.out(wl);
            MemorySegment out = c.bytes(24);
            if (lower == null) {
                c.run(base, c.stubN(f), MemorySegment.NULL, c.inout(x), (long) n, c.options(o), work, wl, out);
            } else {
                c.run(base + "_bounded", c.stubN(f), MemorySegment.NULL, c.inout(x), (long) n, c.in(lower),
                    (long) lower.length, c.in(upper), (long) upper.length, c.options(o), work, wl, out);
            }
            return minimum(c, out);
        }
    }

    private static Minimum quasi(String base, boolean f32, FnGrad g, FnN f, int history, double[] x, Options o) {
        try (Call c = new Call(f32)) {
            int n = x.length;
            boolean lim = base.equals("lbfgs");
            long wl = lim ? len("lbfgs_work_len", n, history) : len(base + "_work_len", n);
            MemorySegment work = c.out(wl);
            MemorySegment out = c.bytes(24);
            MemorySegment stub = g != null ? c.stubGrad(g) : c.stubN(f);
            if (lim) {
                c.run(base, stub, MemorySegment.NULL, c.inout(x), (long) n, (long) history, c.options(o), work, wl,
                    out);
            } else {
                c.run(base, stub, MemorySegment.NULL, c.inout(x), (long) n, c.options(o), work, wl, out);
            }
            return minimum(c, out);
        }
    }

    private static Minimum quasi32(String base, FnGradF32 g, FnNF32 f, int history, float[] x, Options o) {
        double[] t = toD(x);
        try {
            return quasi(base, true, g == null ? null : w(g), f == null ? null : w(f), history, t, o);
        } finally {
            fromD(t, x);
        }
    }

    /**
     * Minimizes a smooth function with the BFGS method; the function gives the gradient.
     *
     * @param f the function: it fills the gradient and returns the value
     * @param x the start point; it holds the best point after the call
     * @param o the options; set gtol, the default is 0
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static Minimum bfgs(FnGrad f, double[] x, Options o) {
        return quasi("bfgs", false, f, null, 0, x, o);
    }

    /**
     * Minimizes a smooth function with the BFGS method (f32 form).
     *
     * @param f the function: it fills the gradient and returns the value
     * @param x the start point; it holds the best point after the call
     * @param o the options; set gtol, the default is 0
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static Minimum bfgs(FnGradF32 f, float[] x, Options o) {
        return quasi32("bfgs", f, null, 0, x, o);
    }

    /**
     * Minimizes a smooth function with the BFGS method and a gradient by differences.
     *
     * @param f the function
     * @param x the start point; it holds the best point after the call
     * @param o the options; set gtol, the default is 0
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static Minimum bfgsFd(FnN f, double[] x, Options o) {
        return quasi("bfgs_fd", false, null, f, 0, x, o);
    }

    /**
     * Minimizes a smooth function with the BFGS method and a gradient by differences (f32 form).
     *
     * @param f the function
     * @param x the start point; it holds the best point after the call
     * @param o the options; set gtol, the default is 0
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static Minimum bfgsFd(FnNF32 f, float[] x, Options o) {
        return quasi32("bfgs_fd", null, f, 0, x, o);
    }

    /**
     * Minimizes a smooth function with the limited-memory BFGS method.
     *
     * @param f the function: it fills the gradient and returns the value
     * @param x the start point; it holds the best point after the call
     * @param history the number of stored pairs
     * @param o the options; set gtol, the default is 0
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static Minimum lbfgs(FnGrad f, double[] x, int history, Options o) {
        return quasi("lbfgs", false, f, null, history, x, o);
    }

    /**
     * Minimizes a smooth function with the limited-memory BFGS method (f32 form).
     *
     * @param f the function: it fills the gradient and returns the value
     * @param x the start point; it holds the best point after the call
     * @param history the number of stored pairs
     * @param o the options; set gtol, the default is 0
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static Minimum lbfgs(FnGradF32 f, float[] x, int history, Options o) {
        return quasi32("lbfgs", f, null, history, x, o);
    }

    private static Minimum fit(String kind, boolean f32, FnVec r, FnVec j, double[] weights, int loss,
                               double scale, double[] x, int m, Options o) {
        try (Call c = new Call(f32)) {
            int n = x.length;
            long wl = len(kind.equals("robust") ? "lm_robust_work_len" : "lm_work_len", m, n);
            MemorySegment work = c.out(wl);
            MemorySegment out = c.bytes(24);
            MemorySegment rs = c.stubVec(r);
            MemorySegment opt = c.options(o);
            switch (kind) {
                case "fd" -> c.run("levenberg_marquardt_fd", rs, MemorySegment.NULL, c.inout(x), (long) n,
                    (long) m, opt, work, wl, out);
                case "weighted" -> c.run("levenberg_marquardt_weighted", rs, c.stubVec(j), MemorySegment.NULL,
                    c.in(weights), (long) weights.length, c.inout(x), (long) n, (long) m, opt, work, wl, out);
                case "robust" -> c.run("levenberg_marquardt_robust", rs, c.stubVec(j), MemorySegment.NULL, loss,
                    c.num(scale), c.inout(x), (long) n, (long) m, opt, work, wl, out);
                default -> c.run("levenberg_marquardt", rs, c.stubVec(j), MemorySegment.NULL, c.inout(x),
                    (long) n, (long) m, opt, work, wl, out);
            }
            return minimum(c, out);
        }
    }

    private static Minimum search32(String base, FnNF32 f, float[] x, float[] lower, float[] upper, Options o) {
        double[] t = toD(x);
        try {
            return search(base, true, w(f), t, lower == null ? null : toD(lower), upper == null ? null : toD(upper), o);
        } finally {
            fromD(t, x);
        }
    }

    private static Minimum fit32(String kind, FnVecF32 r, FnVecF32 j, float[] weights, int loss, float scale,
                                 float[] x, int m, Options o) {
        double[] t = toD(x);
        try {
            return fit(kind, true, w(r), j == null ? null : w(j), weights == null ? null : toD(weights), loss,
                scale, t, m, o);
        } finally {
            fromD(t, x);
        }
    }

    /**
     * Minimizes a function with the simplex method of Nelder and Mead.
     *
     * @param f the function
     * @param x the start point; it holds the best point after the call
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static Minimum nelderMead(FnN f, double[] x, Options o) {
        return search("nelder_mead", false, f, x, null, null, o);
    }

    /**
     * Minimizes a function with the simplex method of Nelder and Mead (f32 form).
     *
     * @param f the function
     * @param x the start point; it holds the best point after the call
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static Minimum nelderMead(FnNF32 f, float[] x, Options o) {
        return search32("nelder_mead", f, x, null, null, o);
    }

    /**
     * Minimizes a function with the simplex method of Nelder and Mead, inside bounds.
     *
     * @param f the function
     * @param x the start point; it holds the best point after the call
     * @param lower the lower bound of each entry
     * @param upper the upper bound of each entry
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static Minimum nelderMeadBounded(FnN f, double[] x, double[] lower, double[] upper, Options o) {
        return search("nelder_mead", false, f, x, lower, upper, o);
    }

    /**
     * Minimizes a function with the simplex method of Nelder and Mead, inside bounds (f32 form).
     *
     * @param f the function
     * @param x the start point; it holds the best point after the call
     * @param lower the lower bound of each entry
     * @param upper the upper bound of each entry
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static Minimum nelderMeadBounded(FnNF32 f, float[] x, float[] lower, float[] upper, Options o) {
        return search32("nelder_mead", f, x, lower, upper, o);
    }

    /**
     * Minimizes a function with the direction-set method of Powell.
     *
     * @param f the function
     * @param x the start point; it holds the best point after the call
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static Minimum powell(FnN f, double[] x, Options o) {
        return search("powell", false, f, x, null, null, o);
    }

    /**
     * Minimizes a function with the direction-set method of Powell (f32 form).
     *
     * @param f the function
     * @param x the start point; it holds the best point after the call
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static Minimum powell(FnNF32 f, float[] x, Options o) {
        return search32("powell", f, x, null, null, o);
    }

    /**
     * Minimizes a function with the direction-set method of Powell, inside bounds.
     *
     * @param f the function
     * @param x the start point; it holds the best point after the call
     * @param lower the lower bound of each entry
     * @param upper the upper bound of each entry
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static Minimum powellBounded(FnN f, double[] x, double[] lower, double[] upper, Options o) {
        return search("powell", false, f, x, lower, upper, o);
    }

    /**
     * Minimizes a function with the direction-set method of Powell, inside bounds (f32 form).
     *
     * @param f the function
     * @param x the start point; it holds the best point after the call
     * @param lower the lower bound of each entry
     * @param upper the upper bound of each entry
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static Minimum powellBounded(FnNF32 f, float[] x, float[] lower, float[] upper, Options o) {
        return search32("powell", f, x, lower, upper, o);
    }

    /**
     * Fits a curve by least squares with the method of Levenberg and Marquardt.
     *
     * @param residual the function that fills the m residuals
     * @param jacobian the function that fills the m by n Jacobian, row by row
     * @param x the start point; it holds the best point after the call
     * @param m the number of residuals
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static Minimum levenbergMarquardt(FnVec residual, FnVec jacobian, double[] x, int m, Options o) {
        return fit("lm", false, residual, jacobian, null, 0, 0, x, m, o);
    }

    /**
     * Fits a curve by least squares with the method of Levenberg and Marquardt (f32 form).
     *
     * @param residual the function that fills the m residuals
     * @param jacobian the function that fills the m by n Jacobian, row by row
     * @param x the start point; it holds the best point after the call
     * @param m the number of residuals
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static Minimum levenbergMarquardt(FnVecF32 residual, FnVecF32 jacobian, float[] x, int m, Options o) {
        return fit32("lm", residual, jacobian, null, 0, 0, x, m, o);
    }

    /**
     * Fits a curve by least squares; the library estimates the Jacobian.
     *
     * @param residual the function that fills the m residuals
     * @param x the start point; it holds the best point after the call
     * @param m the number of residuals
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static Minimum levenbergMarquardtFd(FnVec residual, double[] x, int m, Options o) {
        return fit("fd", false, residual, null, null, 0, 0, x, m, o);
    }

    /**
     * Fits a curve by least squares; the library estimates the Jacobian (f32 form).
     *
     * @param residual the function that fills the m residuals
     * @param x the start point; it holds the best point after the call
     * @param m the number of residuals
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static Minimum levenbergMarquardtFd(FnVecF32 residual, float[] x, int m, Options o) {
        return fit32("fd", residual, null, null, 0, 0, x, m, o);
    }

    /**
     * Fits a curve by weighted least squares.
     *
     * @param residual the function that fills the m residuals
     * @param jacobian the function that fills the m by n Jacobian, row by row
     * @param weights the m weights
     * @param x the start point; it holds the best point after the call
     * @param m the number of residuals
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static Minimum levenbergMarquardtWeighted(FnVec residual, FnVec jacobian, double[] weights,
                                                     double[] x, int m, Options o) {
        return fit("weighted", false, residual, jacobian, weights, 0, 0, x, m, o);
    }

    /**
     * Fits a curve by weighted least squares (f32 form).
     *
     * @param residual the function that fills the m residuals
     * @param jacobian the function that fills the m by n Jacobian, row by row
     * @param weights the m weights
     * @param x the start point; it holds the best point after the call
     * @param m the number of residuals
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static Minimum levenbergMarquardtWeighted(FnVecF32 residual, FnVecF32 jacobian, float[] weights,
                                                     float[] x, int m, Options o) {
        return fit32("weighted", residual, jacobian, weights, 0, 0, x, m, o);
    }

    /**
     * Fits a curve by robust least squares.
     *
     * @param residual the function that fills the m residuals
     * @param jacobian the function that fills the m by n Jacobian, row by row
     * @param loss the loss: 0 linear, 1 soft L1, 2 Huber, 3 Cauchy
     * @param fScale the scale of the residuals for the loss
     * @param x the start point; it holds the best point after the call
     * @param m the number of residuals
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static Minimum levenbergMarquardtRobust(FnVec residual, FnVec jacobian, int loss, double fScale,
                                                   double[] x, int m, Options o) {
        return fit("robust", false, residual, jacobian, null, loss, fScale, x, m, o);
    }

    /**
     * Fits a curve by robust least squares (f32 form).
     *
     * @param residual the function that fills the m residuals
     * @param jacobian the function that fills the m by n Jacobian, row by row
     * @param loss the loss: 0 linear, 1 soft L1, 2 Huber, 3 Cauchy
     * @param fScale the scale of the residuals for the loss
     * @param x the start point; it holds the best point after the call
     * @param m the number of residuals
     * @param o the options
     * @return the result
     * @throws OptimSmallException when the library rejects an input or stops at a limit
     */
    public static Minimum levenbergMarquardtRobust(FnVecF32 residual, FnVecF32 jacobian, int loss, float fScale,
                                                   float[] x, int m, Options o) {
        return fit32("robust", residual, jacobian, null, loss, fScale, x, m, o);
    }
}
