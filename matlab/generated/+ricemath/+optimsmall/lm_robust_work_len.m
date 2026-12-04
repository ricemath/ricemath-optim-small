function result = lm_robust_work_len(m, n)
    % LM_ROBUST_WORK_LEN  Work length of the robust levenberg_marquardt.
    %   RESULT = ricemath.optimsmall.lm_robust_work_len(m, n)
    %
    %   Inputs:
    %     m: number of residuals (count)
    %     n: number of coordinates (count)
    %   Outputs:
    %     result: double array of the broadcast shape of the inputs
    %   Errors:
    %     ricemath:optimsmall:invalid_input: bad argument or sizes that differ
    %     ricemath:optimsmall:<kind name>: a C status
    %
    %   Copyright (c) 2026 Kevin J. Rice

    result = ricemath_optimsmall_call('lm_robust_work_len', m, n);
end
