function [result, err] = odr_fixed(model, deriv, n, m, q, x, y, sigma_x, sigma_y, fixed, lower, upper, beta, delta, cov, options)
    % ODR_FIXED  Calls the corresponding core method, preserving its slice mutations on every status.
    %   RESULT = ricemath.optimsmall.odr_fixed(model, deriv, n, m, q, x, y, sigma_x, sigma_y, fixed, lower, upper, beta, delta, cov, options)
    %
    %   Inputs:
    %     model: real number
    %     deriv: real number
    %     n: real number
    %     m: real number
    %     q: real number
    %     x: real number
    %     y: real number
    %     sigma_x: real number
    %     sigma_y: real number
    %     fixed: real number
    %     lower: real number
    %     upper: real number
    %     beta: real number
    %     delta: real number
    %     cov: real number
    %     options: real number
    %   Outputs:
    %     result: column vector, or result struct including the best x column vector
    %     err: C error detail, or [] on success
    %   Errors:
    %     ricemath:optimsmall:invalid_input: bad argument or sizes that differ
    %     ricemath:optimsmall:<kind name>: a C status
    %
    %   Copyright (c) 2026 Kevin J. Rice

    if nargout < 2
        result = ricemath_optimsmall_call('odr_fixed', model, deriv, n, m, q, x, y, sigma_x, sigma_y, fixed, lower, upper, beta, delta, cov, options);
    else
        [result, err] = ricemath_optimsmall_call('odr_fixed', model, deriv, n, m, q, x, y, sigma_x, sigma_y, fixed, lower, upper, beta, delta, cov, options);
    end
end
