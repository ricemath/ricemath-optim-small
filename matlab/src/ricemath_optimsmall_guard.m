function [guarded, check] = ricemath_optimsmall_guard(fun)
    % RICEMATH_OPTIMSMALL_GUARD  Keep callback errors until the native call returns.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    failure = [];
    guarded = @nested_invoke;
    check = @nested_finish;

    function value = nested_invoke(x, count)
        value = NaN(count, 1);
        if ~isempty(failure)
            return
        end
        try
            result = fun(x);
            if ~isnumeric(result) || ~isreal(result) || issparse(result) || ...
                    numel(result) ~= count || (~isempty(result) && ~isvector(result))
                error('ricemath:optimsmall:callback', 'Callback result has invalid shape or type');
            end
            value = double(result(:));
        catch err
            failure = err;
        end
    end

    function nested_finish()
        if ~isempty(failure)
            rethrow(failure);
        end
    end

end
