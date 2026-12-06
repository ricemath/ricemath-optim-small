function [result, err] = jacobian_fd(f, x, r0)
    % JACOBIAN_FD  Calls the corresponding core method, preserving its slice mutations on every status.
    %   RESULT = ricemath.optimsmall.jacobian_fd(f, x, r0)
    %
    %   Inputs:
    %     f: real number
    %     x: real number
    %     r0: real number
    %   Outputs:
    %     result: column vector, or result struct including the best x column vector
    %     err: C error detail, or [] on success
    %   Errors:
    %     ricemath:optimsmall:invalid_input: bad argument or sizes that differ
    %     ricemath:optimsmall:<kind name>: a C status
    %
    %   Copyright (c) 2026 Kevin J. Rice

    if nargout < 2
        result = ricemath_optimsmall_call('jacobian_fd', f, x, r0);
    else
        [result, err] = ricemath_optimsmall_call('jacobian_fd', f, x, r0);
    end
end
