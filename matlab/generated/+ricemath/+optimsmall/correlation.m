function [result, err] = correlation(cov, n)
    % CORRELATION  Calls the corresponding core method, preserving its slice mutations on every status.
    %   RESULT = ricemath.optimsmall.correlation(cov, n)
    %
    %   Inputs:
    %     cov: real number
    %     n: real number
    %   Outputs:
    %     result: column vector, or result struct including the best x column vector
    %     err: C error detail, or [] on success
    %   Errors:
    %     ricemath:optimsmall:invalid_input: bad argument or sizes that differ
    %     ricemath:optimsmall:<kind name>: a C status
    %
    %   Copyright (c) 2026 Kevin J. Rice

    if nargout < 2
        result = ricemath_optimsmall_call('correlation', cov, n);
    else
        [result, err] = ricemath_optimsmall_call('correlation', cov, n);
    end
end
