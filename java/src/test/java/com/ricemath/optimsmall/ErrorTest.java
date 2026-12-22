package com.ricemath.optimsmall;

/** Checks that an error of the library is a Java exception, and that a callback exception comes back. */
public final class ErrorTest {
    private ErrorTest() {
    }

    private static void check(boolean ok, String message) {
        if (!ok) {
            System.out.println("FAIL: " + message);
            System.exit(1);
        }
    }

    public static void main(String[] args) {
        try {
            OptimSmall.choleskyFactor(new double[] {1, 2, 2, 1}, 2);
            check(false, "no exception for a matrix that is not positive definite");
        } catch (OptimSmallException e) {
            check(e.kind() == ErrorKind.NOT_POSITIVE_DEFINITE, "kind " + e.kind());
        }
        try {
            OptimSmall.choleskyFactor(new double[3], 2);
            check(false, "no exception for a bad length");
        } catch (OptimSmallException e) {
            check(e.kind() == ErrorKind.INVALID_INPUT, "kind " + e.kind());
            check(!e.field().isEmpty() && !e.reason().isEmpty(), "field and reason are set");
        }
        try {
            OptimSmall.golden(x -> {
                throw new IllegalStateException("from the callback");
            }, 0.0, 5.0, OptimSmall.optionsDefault());
            check(false, "the callback exception did not come back");
        } catch (IllegalStateException e) {
            check(e.getMessage().equals("from the callback"), "callback message");
        }
        check(!OptimSmall.version().isEmpty(), "version");
        System.out.println("error ok");
    }
}
