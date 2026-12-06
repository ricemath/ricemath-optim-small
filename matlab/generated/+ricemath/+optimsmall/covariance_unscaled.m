function [result, err] = covariance_unscaled(jac, m, n)
    % COVARIANCE_UNSCALED  Calls the corresponding core method, preserving its slice mutations on every status.
    %   RESULT = ricemath.optimsmall.covariance_unscaled(jac, m, n)
    %
    %   Inputs:
    %     jac: real number
    %     m: real number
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
        result = ricemath_optimsmall_call('covariance_unscaled', jac, m, n);
    else
        [result, err] = ricemath_optimsmall_call('covariance_unscaled', jac, m, n);
    end
end
