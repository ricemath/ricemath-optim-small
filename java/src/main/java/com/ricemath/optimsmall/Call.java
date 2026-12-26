package com.ricemath.optimsmall;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.lang.invoke.MethodHandles;
import java.lang.invoke.MethodType;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

/** The memory and the callbacks of one call. A confined arena holds all memory. */
@SuppressWarnings("restricted")
final class Call implements AutoCloseable {
    private static final MethodHandles.Lookup LOOKUP = MethodHandles.lookup();
    private final Arena arena = Arena.ofConfined();
    private final boolean f32;
    private final MemorySegment detail;
    private final List<Runnable> copyBack = new ArrayList<>();
    private Throwable pending;

    Call(boolean f32) {
        this.f32 = f32;
        this.detail = arena.allocate(208, 8);
    }

    @Override
    public void close() {
        arena.close();
    }

    int size() {
        return f32 ? 4 : 8;
    }

    Object num(double v) {
        return f32 ? (Object) (float) v : (Object) v;
    }

    private double get(MemorySegment s, long i) {
        return f32 ? s.getAtIndex(ValueLayout.JAVA_FLOAT, i) : s.getAtIndex(ValueLayout.JAVA_DOUBLE, i);
    }

    private void put(MemorySegment s, long i, double v) {
        if (f32) {
            s.setAtIndex(ValueLayout.JAVA_FLOAT, i, (float) v);
        } else {
            s.setAtIndex(ValueLayout.JAVA_DOUBLE, i, v);
        }
    }

    MemorySegment in(double[] a) {
        MemorySegment s = arena.allocate(Math.max(1L, (long) a.length * size()), 8);
        for (int i = 0; i < a.length; i++) {
            put(s, i, a[i]);
        }
        return s;
    }

    MemorySegment inout(double[] a) {
        MemorySegment s = in(a);
        copyBack.add(() -> {
            for (int i = 0; i < a.length; i++) {
                a[i] = get(s, i);
            }
        });
        return s;
    }

    MemorySegment out(long count) {
        return arena.allocate(Math.max(1L, count * size()), 8);
    }

    MemorySegment bytes(long count) {
        return arena.allocate(count, 8);
    }

    double[] read(MemorySegment s, int count) {
        double[] r = new double[count];
        for (int i = 0; i < count; i++) {
            r[i] = get(s, i);
        }
        return r;
    }

    double value(MemorySegment s, long index) {
        return get(s, index);
    }

    MemorySegment options(OptimSmall.Options o) {
        MemorySegment s = bytes(48);
        double[] v = {o.xtolAbs(), o.xtolRel(), o.ftolAbs(), o.ftolRel(), o.gtol()};
        for (int i = 0; i < 5; i++) {
            put(s, i, v[i]);
        }
        long at = 5L * size();
        s.set(ValueLayout.JAVA_INT, at, o.maxIter());
        s.set(ValueLayout.JAVA_INT, at + 4, o.maxEvals());
        return s;
    }

    OptimSmall.Options readOptions(MemorySegment s) {
        long at = 5L * size();
        return new OptimSmall.Options(get(s, 0), get(s, 1), get(s, 2), get(s, 3), get(s, 4),
            s.get(ValueLayout.JAVA_INT, at), s.get(ValueLayout.JAVA_INT, at + 4));
    }

    /** Calls the function of the base name and appends the error detail as last argument. */
    void run(String base, Object... args) {
        Object[] all = Arrays.copyOf(args, args.length + 1);
        all[args.length] = detail;
        int status = (Integer) Native.invoke("rm_optimsmall_" + base + (f32 ? "_f32" : ""),
            ValueLayout.JAVA_INT, all);
        for (Runnable r : copyBack) {
            r.run();
        }
        if (pending instanceof RuntimeException e) {
            throw e;
        } else if (pending instanceof Error e) {
            throw e;
        } else if (pending != null) {
            throw new IllegalStateException(pending);
        }
        if (status != 0) {
            throw OptimSmallException.fromC(status, detail);
        }
    }

    private MemorySegment stub(String method, MethodType type, Object fn, FunctionDescriptor fd) {
        try {
            MethodHandle h = LOOKUP.findVirtual(Call.class, method, type).bindTo(this);
            return Linker.nativeLinker().upcallStub(MethodHandles.insertArguments(h, 0, fn), fd, arena);
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException(e);
        }
    }

    private ValueLayout num() {
        return f32 ? ValueLayout.JAVA_FLOAT : ValueLayout.JAVA_DOUBLE;
    }

    MemorySegment stub1(OptimSmall.Fn1 f) {
        Class<?> t = f32 ? float.class : double.class;
        return stub(f32 ? "up1f" : "up1", MethodType.methodType(t, OptimSmall.Fn1.class, t, MemorySegment.class), f,
            FunctionDescriptor.of(num(), num(), ValueLayout.ADDRESS));
    }

    MemorySegment stubN(OptimSmall.FnN f) {
        Class<?> t = f32 ? float.class : double.class;
        return stub(f32 ? "upNf" : "upN",
            MethodType.methodType(t, OptimSmall.FnN.class, MemorySegment.class, long.class, MemorySegment.class), f,
            FunctionDescriptor.of(num(), ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS));
    }

    MemorySegment stubGrad(OptimSmall.FnGrad f) {
        Class<?> t = f32 ? float.class : double.class;
        return stub(f32 ? "upGf" : "upG",
            MethodType.methodType(t, OptimSmall.FnGrad.class, MemorySegment.class, long.class, MemorySegment.class,
                MemorySegment.class), f,
            FunctionDescriptor.of(num(), ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS,
                ValueLayout.ADDRESS));
    }

    MemorySegment stubVec(OptimSmall.FnVec f) {
        return stub("upV", MethodType.methodType(void.class, OptimSmall.FnVec.class, MemorySegment.class,
            long.class, MemorySegment.class, long.class, MemorySegment.class), f,
            FunctionDescriptor.ofVoid(ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS,
                ValueLayout.JAVA_LONG, ValueLayout.ADDRESS));
    }

    MemorySegment bytesIn(byte[] a) {
        MemorySegment s = arena.allocate(Math.max(1L, a.length), 8);
        for (int i = 0; i < a.length; i++) {
            s.set(ValueLayout.JAVA_BYTE, i, a[i]);
        }
        return s;
    }

    MemorySegment stubOdr(OptimSmall.FnOdr f) {
        return stub("upOdr", MethodType.methodType(void.class, OptimSmall.FnOdr.class, MemorySegment.class,
            long.class, MemorySegment.class, long.class, MemorySegment.class, long.class, MemorySegment.class), f,
            FunctionDescriptor.ofVoid(ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS,
                ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS));
    }

    MemorySegment stubOdrDeriv(OptimSmall.FnOdrDeriv f) {
        return stub("upOdrDeriv", MethodType.methodType(void.class, OptimSmall.FnOdrDeriv.class,
            MemorySegment.class, long.class, MemorySegment.class, long.class, MemorySegment.class, long.class,
            MemorySegment.class, long.class, MemorySegment.class), f,
            FunctionDescriptor.ofVoid(ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS,
                ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS,
                ValueLayout.JAVA_LONG, ValueLayout.ADDRESS));
    }

    void upOdr(OptimSmall.FnOdr f, MemorySegment x, long m, MemorySegment b, long p, MemorySegment out, long q,
               MemorySegment ctx) {
        MemorySegment target = out.reinterpret(q * size());
        if (pending != null) {
            fillNaN(target, q);
            return;
        }
        try {
            double[] o = new double[(int) q];
            f.apply(arg(x, m), arg(b, p), o);
            for (int i = 0; i < o.length; i++) {
                put(target, i, o[i]);
            }
        } catch (Throwable t) {
            pending = t;
            fillNaN(target, q);
        }
    }

    void upOdrDeriv(OptimSmall.FnOdrDeriv f, MemorySegment x, long m, MemorySegment b, long p, MemorySegment g,
                    long gl, MemorySegment xd, long xl, MemorySegment ctx) {
        MemorySegment gt = g.reinterpret(gl * size());
        MemorySegment xt = xd.reinterpret(xl * size());
        if (pending != null) {
            fillNaN(gt, gl);
            fillNaN(xt, xl);
            return;
        }
        try {
            double[] go = new double[(int) gl];
            double[] xo = new double[(int) xl];
            f.apply(arg(x, m), arg(b, p), go, xo);
            for (int i = 0; i < go.length; i++) {
                put(gt, i, go[i]);
            }
            for (int i = 0; i < xo.length; i++) {
                put(xt, i, xo[i]);
            }
        } catch (Throwable t) {
            pending = t;
            fillNaN(gt, gl);
            fillNaN(xt, xl);
        }
    }

    private void fillNaN(MemorySegment s, long n) {
        for (long i = 0; i < n; i++) {
            put(s, i, Double.NaN);
        }
    }

    private double[] arg(MemorySegment x, long n) {
        return read(x.reinterpret(n * size()), (int) n);
    }

    double up1(OptimSmall.Fn1 f, double x, MemorySegment ctx) {
        if (pending != null) {
            return Double.NaN;
        }
        try {
            return f.apply(x);
        } catch (Throwable t) {
            pending = t;
            return Double.NaN;
        }
    }

    float up1f(OptimSmall.Fn1 f, float x, MemorySegment ctx) {
        return (float) up1(f, x, ctx);
    }

    double upN(OptimSmall.FnN f, MemorySegment x, long n, MemorySegment ctx) {
        if (pending != null) {
            return Double.NaN;
        }
        try {
            return f.apply(arg(x, n));
        } catch (Throwable t) {
            pending = t;
            return Double.NaN;
        }
    }

    float upNf(OptimSmall.FnN f, MemorySegment x, long n, MemorySegment ctx) {
        return (float) upN(f, x, n, ctx);
    }

    double upG(OptimSmall.FnGrad f, MemorySegment x, long n, MemorySegment g, MemorySegment ctx) {
        if (pending != null) {
            return Double.NaN;
        }
        try {
            double[] o = new double[(int) n];
            double v = f.apply(arg(x, n), o);
            MemorySegment target = g.reinterpret(n * size());
            for (int i = 0; i < o.length; i++) {
                put(target, i, o[i]);
            }
            return v;
        } catch (Throwable t) {
            pending = t;
            return Double.NaN;
        }
    }

    float upGf(OptimSmall.FnGrad f, MemorySegment x, long n, MemorySegment g, MemorySegment ctx) {
        return (float) upG(f, x, n, g, ctx);
    }

    void upV(OptimSmall.FnVec f, MemorySegment x, long n, MemorySegment out, long len, MemorySegment ctx) {
        if (pending != null) {
            return;
        }
        try {
            double[] o = new double[(int) len];
            f.apply(arg(x, n), o);
            MemorySegment target = out.reinterpret(len * size());
            for (int i = 0; i < o.length; i++) {
                put(target, i, o[i]);
            }
        } catch (Throwable t) {
            pending = t;
        }
    }
}
