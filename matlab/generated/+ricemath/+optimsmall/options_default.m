function [result, err] = options_default(cls)
    % OPTIONS_DEFAULT  Writes the default options.
    %   RESULT = ricemath.optimsmall.options_default(cls)
    %
    %   Inputs:
    %     cls: 'double' (default) or 'single' (selects the f32 export)
    %   Outputs:
    %     result: scalar struct with the C field names; single fields for 'single'
    %     err: C error detail, or [] on success
    %   Errors:
    %     ricemath:optimsmall:invalid_input: bad argument or sizes that differ
    %     ricemath:optimsmall:<kind name>: a C status
    %
    %   Copyright (c) 2026 Kevin J. Rice

    if nargin < 1
        cls = 'double';
    end
    if nargout < 2
        result = ricemath_optimsmall_call('options_default', cls);
    else
        [result, err] = ricemath_optimsmall_call('options_default', cls);
    end
end
