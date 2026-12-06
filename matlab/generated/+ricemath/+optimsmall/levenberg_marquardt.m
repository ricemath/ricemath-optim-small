function [result, err] = levenberg_marquardt(residual, jacobian, x, m, options)
    % LEVENBERG_MARQUARDT  Calls the corresponding core method, preserving its slice mutations on every status.
    %   RESULT = ricemath.optimsmall.levenberg_marquardt(residual, jacobian, x, m, options)
    %
    %   Inputs:
    %     residual: real number
    %     jacobian: real number
    %     x: real number
    %     m: real number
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
        result = ricemath_optimsmall_call('levenberg_marquardt', residual, jacobian, x, m, options);
    else
        [result, err] = ricemath_optimsmall_call('levenberg_marquardt', residual, jacobian, x, m, options);
    end
end
