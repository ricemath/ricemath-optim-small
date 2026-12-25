function [result, err] = curve_fit(curve, x, y, weights, p, options)
    % CURVE_FIT  Calls the corresponding core method, preserving its slice mutations on every status.
    %   RESULT = ricemath.optimsmall.curve_fit(curve, x, y, weights, p, options)
    %
    %   Inputs:
    %     curve: real number
    %     x: real number
    %     y: real number
    %     weights: real number
    %     p: real number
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
        result = ricemath_optimsmall_call('curve_fit', curve, x, y, weights, p, options);
    else
        [result, err] = ricemath_optimsmall_call('curve_fit', curve, x, y, weights, p, options);
    end
end
