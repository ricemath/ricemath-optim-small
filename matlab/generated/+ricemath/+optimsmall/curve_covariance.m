function [result, err] = curve_covariance(curve, x, weights, p, cost, cov)
    % CURVE_COVARIANCE  Calls the corresponding core method, preserving its slice mutations on every status.
    %   RESULT = ricemath.optimsmall.curve_covariance(curve, x, weights, p, cost, cov)
    %
    %   Inputs:
    %     curve: real number
    %     x: real number
    %     weights: real number
    %     p: real number
    %     cost: real number
    %     cov: real number
    %   Outputs:
    %     result: column vector, or result struct including the best x column vector
    %     err: C error detail, or [] on success
    %   Errors:
    %     ricemath:optimsmall:invalid_input: bad argument or sizes that differ
    %     ricemath:optimsmall:<kind name>: a C status
    %
    %   Copyright (c) 2026 Kevin J. Rice

    if nargout < 2
        result = ricemath_optimsmall_call('curve_covariance', curve, x, weights, p, cost, cov);
    else
        [result, err] = ricemath_optimsmall_call('curve_covariance', curve, x, weights, p, cost, cov);
    end
end
