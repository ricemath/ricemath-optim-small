function result = lm_robust_work_len(m, n)
    % LM_ROBUST_WORK_LEN  Call the C export lm_robust_work_len.
    %   RESULT = ricemath.optimsmall.lm_robust_work_len(m, n)
    %
    %   Inputs:
    %     m: real number
    %     n: real number
    %   Outputs:
    %     result: double array of the broadcast input shape
    %   Errors:
    %     ricemath:optimsmall:invalid_input: bad argument or sizes that differ
    %     ricemath:optimsmall:<kind name>: a C status
    %
    %   Copyright (c) 2026 Kevin J. Rice

    result = ricemath_optimsmall_call('lm_robust_work_len', m, n);
end
