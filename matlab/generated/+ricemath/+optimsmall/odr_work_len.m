function [result, err] = odr_work_len(n, p, m, q)
    % ODR_WORK_LEN  Call the C export odr_work_len.
    %   RESULT = ricemath.optimsmall.odr_work_len(n, p, m, q)
    %
    %   Inputs:
    %     n: real number
    %     p: real number
    %     m: real number
    %     q: real number
    %   Outputs:
    %     result: double array of the broadcast input shape
    %     err: C error detail, or [] on success
    %   Errors:
    %     ricemath:optimsmall:invalid_input: bad argument or sizes that differ
    %     ricemath:optimsmall:<kind name>: a C status
    %
    %   Copyright (c) 2026 Kevin J. Rice

    if nargout < 2
        result = ricemath_optimsmall_call('odr_work_len', n, p, m, q);
    else
        [result, err] = ricemath_optimsmall_call('odr_work_len', n, p, m, q);
    end
end
