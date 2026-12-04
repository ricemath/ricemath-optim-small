function result = powell_work_len(n)
    % POWELL_WORK_LEN  Work length of powell for n coordinates.
    %   RESULT = ricemath.optimsmall.powell_work_len(n)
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

    result = ricemath_optimsmall_call('powell_work_len', n);
end
