function [result, err] = curve_work_len(curve, m)
    % CURVE_WORK_LEN  Call the C export curve_work_len.
    %   RESULT = ricemath.optimsmall.curve_work_len(curve, m)
    %
    %   Inputs:
    %     curve: real number
    %     m: real number
    %   Outputs:
    %     result: double array of the broadcast input shape
    %     err: C error detail, or [] on success
    %   Errors:
    %     ricemath:optimsmall:invalid_input: bad argument or sizes that differ
    %     ricemath:optimsmall:<kind name>: a C status
    %
    %   Copyright (c) 2026 Kevin J. Rice

    if nargout < 2
        result = ricemath_optimsmall_call('curve_work_len', curve, m);
    else
        [result, err] = ricemath_optimsmall_call('curve_work_len', curve, m);
    end
end
