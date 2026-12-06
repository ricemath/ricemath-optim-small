function [result, err] = hessian_fd(f, x)
    % HESSIAN_FD  Calls the corresponding core method, preserving its slice mutations on every status.
    %   RESULT = ricemath.optimsmall.hessian_fd(f, x)
    %
    %   Inputs:
    %     f: real number
    %     x: real number
    %   Outputs:
    %     result: column vector, or result struct including the best x column vector
    %     err: C error detail, or [] on success
    %   Errors:
    %     ricemath:optimsmall:invalid_input: bad argument or sizes that differ
    %     ricemath:optimsmall:<kind name>: a C status
    %
    %   Copyright (c) 2026 Kevin J. Rice

    if nargout < 2
        result = ricemath_optimsmall_call('hessian_fd', f, x);
    else
        [result, err] = ricemath_optimsmall_call('hessian_fd', f, x);
    end
end
