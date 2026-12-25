function [result, err] = nnls_with_sum_constraint(a, m, n, b, total)
    % NNLS_WITH_SUM_CONSTRAINT  Calls the corresponding core method, preserving its slice mutations on every status.
    %   RESULT = ricemath.optimsmall.nnls_with_sum_constraint(a, m, n, b, total)
    %
    %   Inputs:
    %     a: real number
    %     m: real number
    %     n: real number
    %     b: real number
    %     total: real number
    %   Outputs:
    %     result: column vector, or result struct including the best x column vector
    %     err: C error detail, or [] on success
    %   Errors:
    %     ricemath:optimsmall:invalid_input: bad argument or sizes that differ
    %     ricemath:optimsmall:<kind name>: a C status
    %
    %   Copyright (c) 2026 Kevin J. Rice

    if nargout < 2
        result = ricemath_optimsmall_call('nnls_with_sum_constraint', a, m, n, b, total);
    else
        [result, err] = ricemath_optimsmall_call('nnls_with_sum_constraint', a, m, n, b, total);
    end
end
