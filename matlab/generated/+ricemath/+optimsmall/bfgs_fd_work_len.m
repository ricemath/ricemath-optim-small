function [result, err] = bfgs_fd_work_len(n)
    % BFGS_FD_WORK_LEN  Call the C export bfgs_fd_work_len.
    %   RESULT = ricemath.optimsmall.bfgs_fd_work_len(n)
    %
    %   Inputs:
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
        result = ricemath_optimsmall_call('bfgs_fd_work_len', n);
    else
        [result, err] = ricemath_optimsmall_call('bfgs_fd_work_len', n);
    end
end
