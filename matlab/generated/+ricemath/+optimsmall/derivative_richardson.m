function [result, err] = derivative_richardson(f, x)
    % DERIVATIVE_RICHARDSON  Calls the corresponding core method, preserving its slice mutations on every status.
    %   RESULT = ricemath.optimsmall.derivative_richardson(f, x)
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
        result = ricemath_optimsmall_call('derivative_richardson', f, x);
    else
        [result, err] = ricemath_optimsmall_call('derivative_richardson', f, x);
    end
end
