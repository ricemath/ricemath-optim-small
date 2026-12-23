package com.ricemath.optimsmall;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.nio.charset.StandardCharsets;

/** The error of a call. It holds the error kind and the fields of the error detail. */
public final class OptimSmallException extends RuntimeException {
    private static final long serialVersionUID = 1L;
    private static final int SET_EXPECTED = 1;
    private static final int SET_FOUND = 2;
    private static final int SET_INDEX = 4;
    private static final int SET_EXPECTED_VALUE = 8;
    private static final int SET_FOUND_VALUE = 16;

    /** The C error detail field {@code kind}. */
    private final ErrorKind kind;
    /** The C error detail field {@code position}. */
    private final Integer position;
    /** The C error detail field {@code field}. */
    private final String field;
    /** The C error detail field {@code reason}. */
    private final String reason;
    /** The C error detail field {@code expected}. */
    private final Long expected;
    /** The C error detail field {@code found}. */
    private final Long found;
    /** The C error detail field {@code index}. */
    private final Long index;
    /** The C error detail field {@code expectedValue}. */
    private final Double expectedValue;
    /** The C error detail field {@code foundValue}. */
    private final Double foundValue;

    OptimSmallException(String message) {
        super(message);
        kind = ErrorKind.UNKNOWN_ERROR;
        position = null;
        field = "";
        reason = message;
        expected = null;
        found = null;
        index = null;
        expectedValue = null;
        foundValue = null;
    }

    private OptimSmallException(int code, MemorySegment d) {
        super(ErrorKind.of(code & 255) + ": " + text(d, 48, 32) + ": " + text(d, 80, 128));
        kind = ErrorKind.of(code & 255);
        position = (code >> 8) == 0 ? null : (code >> 8) - 1;
        int set = d.get(ValueLayout.JAVA_INT, 4);
        field = text(d, 48, 32);
        reason = text(d, 80, 128);
        expected = (set & SET_EXPECTED) != 0 ? d.get(ValueLayout.JAVA_LONG, 8) : null;
        found = (set & SET_FOUND) != 0 ? d.get(ValueLayout.JAVA_LONG, 16) : null;
        index = (set & SET_INDEX) != 0 ? d.get(ValueLayout.JAVA_LONG, 24) : null;
        expectedValue = (set & SET_EXPECTED_VALUE) != 0 ? d.get(ValueLayout.JAVA_DOUBLE, 32) : null;
        foundValue = (set & SET_FOUND_VALUE) != 0 ? d.get(ValueLayout.JAVA_DOUBLE, 40) : null;
    }

    static OptimSmallException fromC(int code, MemorySegment detail) {
        return new OptimSmallException(code, detail);
    }

    private static String text(MemorySegment d, long offset, int max) {
        int n = 0;
        while (n < max && d.get(ValueLayout.JAVA_BYTE, offset + n) != 0) {
            n++;
        }
        byte[] bytes = new byte[n];
        MemorySegment.copy(d, ValueLayout.JAVA_BYTE, offset, bytes, 0, n);
        return new String(bytes, StandardCharsets.UTF_8);
    }

    /**
     * Returns the error kind.
     *
     * @return the kind
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * Returns the position of the argument that caused the error.
     *
     * @return the position counted from 0, or null when there is none
     */
    public Integer position() {
        return position;
    }

    /**
     * Returns the name of the input or option that caused the error.
     *
     * @return the name, or an empty text
     */
    public String field() {
        return field;
    }

    /**
     * Returns the reason in plain words.
     *
     * @return the reason, or an empty text
     */
    public String reason() {
        return reason;
    }

    /**
     * Returns the expected count or length.
     *
     * @return the value, or null when it is not set
     */
    public Long expected() {
        return expected;
    }

    /**
     * Returns the count or length that was found.
     *
     * @return the value, or null when it is not set
     */
    public Long found() {
        return found;
    }

    /**
     * Returns the index of the bad entry.
     *
     * @return the index, or null when it is not set
     */
    public Long index() {
        return index;
    }

    /**
     * Returns the expected number.
     *
     * @return the value, or null when it is not set
     */
    public Double expectedValue() {
        return expectedValue;
    }

    /**
     * Returns the number that was found.
     *
     * @return the value, or null when it is not set
     */
    public Double foundValue() {
        return foundValue;
    }
}
