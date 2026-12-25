function [result, err] = nnls_weighted(a, m, n, b, sigma)
    % NNLS_WEIGHTED  Calls the corresponding core method, preserving its slice mutations on every status.
    %   RESULT = ricemath.optimsmall.nnls_weighted(a, m, n, b, sigma)
    %
    %   Inputs:
    %     a: real number
    %     m: real number
    %     n: real number
    %     b: real number
    %     sigma: real number
    %   Outputs:
    %     result: column vector, or result struct including the best x column vector
    %     err: C error detail, or [] on success
    %   Errors:
    %     ricemath:optimsmall:invalid_input: bad argument or sizes that differ
    %     ricemath:optimsmall:<kind name>: a C status
    %
    %   Copyright (c) 2026 Kevin J. Rice

    if nargout < 2
        result = ricemath_optimsmall_call('nnls_weighted', a, m, n, b, sigma);
    else
        [result, err] = ricemath_optimsmall_call('nnls_weighted', a, m, n, b, sigma);
    end
end
