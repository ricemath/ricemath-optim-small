function [result, err] = error_kind_name(code)
    % ERROR_KIND_NAME  Call the C export error_kind_name.
    %   RESULT = ricemath.optimsmall.error_kind_name(code)
    %
    %   Inputs:
    %     code: real number
    %   Outputs:
    %     result: char row vector
    %     err: C error detail, or [] on success
    %   Errors:
    %     ricemath:optimsmall:invalid_input: bad argument or sizes that differ
    %     ricemath:optimsmall:<kind name>: a C status
    %
    %   Copyright (c) 2026 Kevin J. Rice

    if nargout < 2
        result = ricemath_optimsmall_call('error_kind_name', code);
    else
        [result, err] = ricemath_optimsmall_call('error_kind_name', code);
    end
end
