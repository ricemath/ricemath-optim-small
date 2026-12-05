function result = levenberg_marquardt_fd(residual, x, m, options)
    % LEVENBERG_MARQUARDT_FD  Calls the corresponding core method, preserving its slice mutations on every status.
    %   RESULT = ricemath.optimsmall.levenberg_marquardt_fd(residual, x, m, options)
    %
    %   Inputs:
    %     residual: real number
    %     x: real number
    %     m: real number
    %     options: real number
    %   Outputs:
    %     result: column vector, or result struct including the best x column vector
    %   Errors:
    %     ricemath:optimsmall:invalid_input: bad argument or sizes that differ
    %     ricemath:optimsmall:<kind name>: a C status
    %
    %   Copyright (c) 2026 Kevin J. Rice

    result = ricemath_optimsmall_call('levenberg_marquardt_fd', residual, x, m, options);
end
