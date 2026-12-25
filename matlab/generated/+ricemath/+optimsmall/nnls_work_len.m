function [result, err] = nnls_work_len(m, n)
    % NNLS_WORK_LEN  Call the C export nnls_work_len.
    %   RESULT = ricemath.optimsmall.nnls_work_len(m, n)
    %
    %   Inputs:
    %     m: real number
    %     n: real number
    %   Outputs:
    %     result: double array of the broadcast input shape
    %     err: C error detail, or [] on success
    %   Errors:
    %     ricemath:optimsmall:invalid_input: bad argument or sizes that differ
    %     ricemath:optimsmall:<kind name>: a C status
    %
    %   Copyright (c) 2026 Kevin J. Rice

    if nargout < 2
        result = ricemath_optimsmall_call('nnls_work_len', m, n);
    else
        [result, err] = ricemath_optimsmall_call('nnls_work_len', m, n);
    end
end
