function [result, err] = bracket_min(f, a, b, options)
    % BRACKET_MIN  Finds a downhill bracket.
    %   RESULT = ricemath.optimsmall.bracket_min(f, a, b, options)
    %
    %   Inputs:
    %     f: real number
    %     a: real number
    %     b: real number
    %     options: real number
    %   Outputs:
    %     result: column vector, or result struct including the best x column vector
    %     err: C error detail, or [] on success
    %   Errors:
    %     ricemath:optimsmall:invalid_input: bad argument or sizes that differ
    %     ricemath:optimsmall:<kind name>: a C status
    %
    %   Copyright (c) 2026 Kevin J. Rice

    if nargout < 2
        result = ricemath_optimsmall_call('bracket_min', f, a, b, options);
    else
        [result, err] = ricemath_optimsmall_call('bracket_min', f, a, b, options);
    end
end
