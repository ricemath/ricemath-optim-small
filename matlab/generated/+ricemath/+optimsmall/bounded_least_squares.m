function [result, err] = bounded_least_squares(a, m, n, b, lower, upper)
    % BOUNDED_LEAST_SQUARES  Calls the corresponding core method, preserving its slice mutations on every status.
    %   RESULT = ricemath.optimsmall.bounded_least_squares(a, m, n, b, lower, upper)
    %
    %   Inputs:
    %     a: real number
    %     m: real number
    %     n: real number
    %     b: real number
    %     lower: real number
    %     upper: real number
    %   Outputs:
    %     result: column vector, or result struct including the best x column vector
    %     err: C error detail, or [] on success
    %   Errors:
    %     ricemath:optimsmall:invalid_input: bad argument or sizes that differ
    %     ricemath:optimsmall:<kind name>: a C status
    %
    %   Copyright (c) 2026 Kevin J. Rice

    if nargout < 2
        result = ricemath_optimsmall_call('bounded_least_squares', a, m, n, b, lower, upper);
    else
        [result, err] = ricemath_optimsmall_call('bounded_least_squares', a, m, n, b, lower, upper);
    end
end
