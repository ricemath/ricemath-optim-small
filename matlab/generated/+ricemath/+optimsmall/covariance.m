function result = covariance(jac, m, n, cost)
    % COVARIANCE  Calls the corresponding core method, preserving its slice mutations on every status.
    %   RESULT = ricemath.optimsmall.covariance(jac, m, n, cost)
    %
    %   Inputs:
    %     jac: real number
    %     m: real number
    %     n: real number
    %     cost: real number
    %   Outputs:
    %     result: column vector, or result struct including the best x column vector
    %   Errors:
    %     ricemath:optimsmall:invalid_input: bad argument or sizes that differ
    %     ricemath:optimsmall:<kind name>: a C status
    %
    %   Copyright (c) 2026 Kevin J. Rice

    result = ricemath_optimsmall_call('covariance', jac, m, n, cost);
end
