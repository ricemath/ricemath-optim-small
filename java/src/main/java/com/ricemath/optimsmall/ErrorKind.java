package com.ricemath.optimsmall;

/** The kind of an error that the library reports. */
public enum ErrorKind {
    /** An input is invalid. */
    INVALID_INPUT,
    /** A starting function value is not finite. */
    NON_FINITE_VALUE,
    /** An iteration or evaluation limit was reached. */
    ITERATION_LIMIT,
    /** A matrix pivot is not positive. */
    NOT_POSITIVE_DEFINITE,
    /** A required pointer is null. */
    NULL_POINTER,
    /** The native call panicked. */
    PANIC,
    /** An unrecognized error. */
    UNKNOWN_ERROR;

    static ErrorKind of(int kind) {
        return switch (kind) {
            case 1 -> INVALID_INPUT;
            case 2 -> NON_FINITE_VALUE;
            case 3 -> ITERATION_LIMIT;
            case 4 -> NOT_POSITIVE_DEFINITE;
            case 5 -> NULL_POINTER;
            case 6 -> PANIC;
            default -> UNKNOWN_ERROR;
        };
    }
}
