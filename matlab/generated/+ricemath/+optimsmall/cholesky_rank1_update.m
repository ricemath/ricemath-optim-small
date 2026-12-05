function result = cholesky_rank1_update(l, n, v)
    % CHOLESKY_RANK1_UPDATE  Calls the corresponding core method, preserving its slice mutations on every status.
    %   RESULT = ricemath.optimsmall.cholesky_rank1_update(l, n, v)
    %
    %   Inputs:
    %     l: real number
    %     n: real number
    %     v: real number
    %   Outputs:
    %     result: column vector, or result struct including the best x column vector
    %   Errors:
    %     ricemath:optimsmall:invalid_input: bad argument or sizes that differ
    %     ricemath:optimsmall:<kind name>: a C status
    %
    %   Copyright (c) 2026 Kevin J. Rice

    result = ricemath_optimsmall_call('cholesky_rank1_update', l, n, v);
end
