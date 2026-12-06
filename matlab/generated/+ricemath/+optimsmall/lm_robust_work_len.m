function [result, err] = lm_robust_work_len(m, n)
    % LM_ROBUST_WORK_LEN  Call the C export lm_robust_work_len.
    %   RESULT = ricemath.optimsmall.lm_robust_work_len(m, n)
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
        result = ricemath_optimsmall_call('lm_robust_work_len', m, n);
    else
        [result, err] = ricemath_optimsmall_call('lm_robust_work_len', m, n);
    end
end
