function [result, err] = curve_half_response_u(curve, p, cov, out_sigma)
    % CURVE_HALF_RESPONSE_U  Calls the corresponding core method, preserving its slice mutations on every status.
    %   RESULT = ricemath.optimsmall.curve_half_response_u(curve, p, cov, out_sigma)
    %
    %   Inputs:
    %     curve: real number
    %     p: real number
    %     cov: real number
    %     out_sigma: real number
    %   Outputs:
    %     result: column vector, or result struct including the best x column vector
    %     err: C error detail, or [] on success
    %   Errors:
    %     ricemath:optimsmall:invalid_input: bad argument or sizes that differ
    %     ricemath:optimsmall:<kind name>: a C status
    %
    %   Copyright (c) 2026 Kevin J. Rice

    if nargout < 2
        result = ricemath_optimsmall_call('curve_half_response_u', curve, p, cov, out_sigma);
    else
        [result, err] = ricemath_optimsmall_call('curve_half_response_u', curve, p, cov, out_sigma);
    end
end
