package com.ricemath.optimsmall;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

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
