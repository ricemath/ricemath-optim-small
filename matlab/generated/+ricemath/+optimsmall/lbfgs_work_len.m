function [result, err] = lbfgs_work_len(n, history)
    % LBFGS_WORK_LEN  Call the C export lbfgs_work_len.
    %   RESULT = ricemath.optimsmall.lbfgs_work_len(n, history)
    %
    %   Inputs:
    %     n: real number
    %     history: real number
    %   Outputs:
    %     result: double array of the broadcast input shape
    %     err: C error detail, or [] on success
    %   Errors:
    %     ricemath:optimsmall:invalid_input: bad argument or sizes that differ
    %     ricemath:optimsmall:<kind name>: a C status
    %
    %   Copyright (c) 2026 Kevin J. Rice

    if nargout < 2
        result = ricemath_optimsmall_call('lbfgs_work_len', n, history);
    else
        [result, err] = ricemath_optimsmall_call('lbfgs_work_len', n, history);
    end
end
