function [result, err] = bfgs_fd(f, x, options)
    % BFGS_FD  Calls the corresponding core method, preserving its slice mutations on every status.
    %   RESULT = ricemath.optimsmall.bfgs_fd(f, x, options)
    %
    %   Inputs:
    %     f: real number
    %     x: real number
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
        result = ricemath_optimsmall_call('bfgs_fd', f, x, options);
    else
        [result, err] = ricemath_optimsmall_call('bfgs_fd', f, x, options);
    end
end
