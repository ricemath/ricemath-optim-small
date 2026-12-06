function [result, err] = cholesky_logdet(l, n)
    % CHOLESKY_LOGDET  Calls the corresponding core method, preserving its slice mutations on every status.
    %   RESULT = ricemath.optimsmall.cholesky_logdet(l, n)
    %
    %   Inputs:
    %     l: real number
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
        result = ricemath_optimsmall_call('cholesky_logdet', l, n);
    else
        [result, err] = ricemath_optimsmall_call('cholesky_logdet', l, n);
    end
end
