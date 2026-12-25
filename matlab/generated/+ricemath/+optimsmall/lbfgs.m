function [result, err] = lbfgs(f, x, history, options)
    % LBFGS  Calls the corresponding core method, preserving its slice mutations on every status.
    %   RESULT = ricemath.optimsmall.lbfgs(f, x, history, options)
    %
    %   Inputs:
    %     f: real number
    %     x: real number
    %     history: real number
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
        result = ricemath_optimsmall_call('lbfgs', f, x, history, options);
    else
        [result, err] = ricemath_optimsmall_call('lbfgs', f, x, history, options);
    end
end
