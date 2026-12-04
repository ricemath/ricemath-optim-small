function result = version()
    % VERSION  Call the C export version.
    %   RESULT = ricemath.optimsmall.version()
    %
    %   Inputs:
    %     none
    %   Outputs:
    %     result: char row vector
    %   Errors:
    %     ricemath:optimsmall:invalid_input: bad argument or sizes that differ
    %     ricemath:optimsmall:<kind name>: a C status
    %
    %   Copyright (c) 2026 Kevin J. Rice

    result = ricemath_optimsmall_call('version');
end
