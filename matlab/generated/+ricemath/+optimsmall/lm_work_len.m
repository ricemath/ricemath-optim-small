function result = lm_work_len(m, n)
    % LM_WORK_LEN  Work length of levenberg_marquardt for m residuals and n coordinates.
    %   RESULT = ricemath.optimsmall.lm_work_len(m, n)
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

    result = ricemath_optimsmall_call('lm_work_len', m, n);
end
