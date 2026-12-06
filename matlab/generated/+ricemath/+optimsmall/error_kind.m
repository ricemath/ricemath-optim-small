function [result, err] = error_kind(code)
    % ERROR_KIND  Call the C export error_kind.
    %   RESULT = ricemath.optimsmall.error_kind(code)
    %
    %   Inputs:
    %     code: real number
    %   Outputs:
    %     result: double array of the broadcast input shape
    %     err: C error detail, or [] on success
    %   Errors:
    %     ricemath:optimsmall:invalid_input: bad argument or sizes that differ
    %     ricemath:optimsmall:<kind name>: a C status
    %
    %   Copyright (c) 2026 Kevin J. Rice

    if nargout < 2
        result = ricemath_optimsmall_call('error_kind', code);
    else
        [result, err] = ricemath_optimsmall_call('error_kind', code);
    end
end
