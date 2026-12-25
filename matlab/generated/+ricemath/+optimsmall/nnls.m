function [result, err] = nnls(a, m, n, b, x, out_residual_norm, out_iterations, out_free_count)
    % NNLS  Calls the corresponding core method, preserving its slice mutations on every status.
    %   RESULT = ricemath.optimsmall.nnls(a, m, n, b, x, out_residual_norm, out_iterations, out_free_count)
    %
    %   Inputs:
    %     a: real number
    %     m: real number
    %     n: real number
    %     b: real number
    %     x: real number
    %     out_residual_norm: real number
    %     out_iterations: real number
    %     out_free_count: real number
    %   Outputs:
    %     result: column vector, or result struct including the best x column vector
    %     err: C error detail, or [] on success
    %   Errors:
    %     ricemath:optimsmall:invalid_input: bad argument or sizes that differ
    %     ricemath:optimsmall:<kind name>: a C status
    %
    %   Copyright (c) 2026 Kevin J. Rice

    if nargout < 2
        result = ricemath_optimsmall_call('nnls', a, m, n, b, x, out_residual_norm, out_iterations, out_free_count);
    else
        [result, err] = ricemath_optimsmall_call('nnls', a, m, n, b, x, out_residual_norm, out_iterations, out_free_count);
    end
end
