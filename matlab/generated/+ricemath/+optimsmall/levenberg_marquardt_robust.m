function [result, err] = levenberg_marquardt_robust(residual, jacobian, loss, f_scale, x, m, options)
    % LEVENBERG_MARQUARDT_ROBUST  Calls the corresponding core method, preserving its slice mutations on every status.
    %   RESULT = ricemath.optimsmall.levenberg_marquardt_robust(residual, jacobian, loss, f_scale, x, m, options)
    %
    %   Inputs:
    %     residual: real number
    %     jacobian: real number
    %     loss: real number
    %     f_scale: real number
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
        result = ricemath_optimsmall_call('levenberg_marquardt_robust', residual, jacobian, loss, f_scale, x, m, options);
    else
        [result, err] = ricemath_optimsmall_call('levenberg_marquardt_robust', residual, jacobian, loss, f_scale, x, m, options);
    end
end
