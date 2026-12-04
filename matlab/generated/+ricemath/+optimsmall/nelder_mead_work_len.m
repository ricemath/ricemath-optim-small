function result = nelder_mead_work_len(n)
    % NELDER_MEAD_WORK_LEN  Work length of nelder_mead for n coordinates.
    %   RESULT = ricemath.optimsmall.nelder_mead_work_len(n)
    %
    %   Inputs:
    %     n: number of coordinates (count)
    %   Outputs:
    %     result: double array of the broadcast shape of the inputs
    %   Errors:
    %     ricemath:optimsmall:invalid_input: bad argument or sizes that differ
    %     ricemath:optimsmall:<kind name>: a C status
    %
    %   Copyright (c) 2026 Kevin J. Rice

    result = ricemath_optimsmall_call('nelder_mead_work_len', n);
end
