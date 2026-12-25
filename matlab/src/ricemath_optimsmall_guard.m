function [guarded, check] = ricemath_optimsmall_guard(fun)
    % RICEMATH_OPTIMSMALL_GUARD  Keep callback errors until the native call returns.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    failure = [];
    guarded = @Invoke;
    check = @Finish;

    function [value, grad] = Invoke(x, count)
        if nargout > 1
            [value, grad] = InvokeSlope(x, count);
            return
        end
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

    function [value, grad] = InvokeSlope(x, count)
        value = NaN;
        grad = NaN(count, 1);
        if ~isempty(failure)
            return
        end
        try
            [v, g] = fun(x);
            if ~isnumeric(v) || ~isreal(v) || ~isscalar(v) || ~isnumeric(g) || ...
                    ~isreal(g) || issparse(g) || numel(g) ~= count
                error('ricemath:optimsmall:callback', 'Callback result has invalid shape or type');
            end
            value = double(v);
            grad = double(g(:));
        catch err
            failure = err;
        end
    end

    function Finish()
        if ~isempty(failure)
            rethrow(failure);
        end
    end

end
