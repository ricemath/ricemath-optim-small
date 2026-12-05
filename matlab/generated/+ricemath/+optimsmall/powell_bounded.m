function result = powell_bounded(f, x, lower, upper, options)
    % POWELL_BOUNDED  Calls the corresponding core method, preserving its slice mutations on every status.
    %   RESULT = ricemath.optimsmall.powell_bounded(f, x, lower, upper, options)
    %
    %   Inputs:
    %     f: real number
    %     x: real number
    %     lower: real number
    %     upper: real number
    %     options: real number
    %   Outputs:
    %     result: column vector, or result struct including the best x column vector
    %   Errors:
    %     ricemath:optimsmall:invalid_input: bad argument or sizes that differ
    %     ricemath:optimsmall:<kind name>: a C status
    %
    %   Copyright (c) 2026 Kevin J. Rice

    result = ricemath_optimsmall_call('powell_bounded', f, x, lower, upper, options);
end
