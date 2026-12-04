function result = error_kind_name(code)
    % ERROR_KIND_NAME  Call the C export error_kind_name.
    %   RESULT = ricemath.optimsmall.error_kind_name(code)
    %
    %   Inputs:
    %     code: status code of the C library (integer, no unit)
    %   Outputs:
    %     result: char row vector
    %   Errors:
    %     ricemath:optimsmall:invalid_input: bad argument or sizes that differ
    %     ricemath:optimsmall:<kind name>: a C status
    %
    %   Copyright (c) 2026 Kevin J. Rice

    result = ricemath_optimsmall_call('error_kind_name', code);
end
