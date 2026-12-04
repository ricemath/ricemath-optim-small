function result = error_kind(code)
    % ERROR_KIND  Kind number of a C status code.
    %   RESULT = ricemath.optimsmall.error_kind(code)
    %
    %   Inputs:
    %     code: status code of the C library (integer, no unit)
    %   Outputs:
    %     result: double array of the broadcast shape of the inputs
    %   Errors:
    %     ricemath:optimsmall:invalid_input: bad argument or sizes that differ
    %     ricemath:optimsmall:<kind name>: a C status
    %
    %   Copyright (c) 2026 Kevin J. Rice

    result = ricemath_optimsmall_call('error_kind', code);
end
