function [result, err] = ricemath_optimsmall_call(name, varargin)
    % RICEMATH_OPTIMSMALL_CALL  Call one function of the C library through the MEX gateway.
    %   A trailing 'single' or 'double' selects the f32 or the f64 export; a single input
    %   selects the f32 export. Errors: ricemath:optimsmall:invalid_input, or
    %   ricemath:optimsmall:<kind name> for a C status.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    id = 'ricemath:optimsmall:invalid_input';
    use_single = 0;
    args = varargin;
    if ~isempty(args) && ischar(args{end})
        if ~any(strcmp(args{end}, {'single', 'double'}))
            error(id, '%s: class must be single or double', name);
        end
        use_single = double(strcmp(args{end}, 'single'));
        args(end) = [];
    end
    checks = {};
    for k = 1:numel(args)
        if isa(args{k}, 'function_handle')
            [args{k}, checks{end + 1}] = ricemath_optimsmall_guard(args{k});
            continue
        end
        if isstruct(args{k})
            continue
        end
        if ~(isnumeric(args{k}) || islogical(args{k})) || ~isreal(args{k})
            error(id, '%s: real numeric arrays expected', name);
        end
        use_single = use_single || isa(args{k}, 'single');
        args{k} = double(args{k});
    end
    try
        [result, detail] = ricemath_optimsmall_mex('call', name, double(use_single), args{:});
    catch thrown
        for k = 1:numel(checks)
            checks{k}();
        end
        rethrow(thrown);
    end
    for k = 1:numel(checks)
        checks{k}();
    end
    err = [];
    if detail.status == 0
        return
    end
    err = describe(detail, result);
    result = [];
    finish(err, nargout);
end

function err = describe(detail, result)
    % Convert presence bits and preserve the core Display wording.
    err = detail;
    err.kind_name = ricemath.optimsmall.error_kind_name(detail.status);
    names = {'expected', 'found', 'index', 'expected_value', 'found_value'};
    for k = 1:numel(names)
        if ~bitget(detail.set, k)
            err = rmfield(err, names{k});
        end
    end
    switch mod(detail.status, 256)
        case 1
            message = sprintf('invalid input %s: %s', detail.field, detail.reason);
        case 2
            message = sprintf('non-finite function value at the start (%d evaluations)', ...
                              detail.found);
        case 3
            err.best = result;
            if isfield(result, 'fb')
                result.value = result.fb;
                result.iterations = detail.found;
            end
            message = sprintf(['limit reached after %d iterations and %d evaluations, ' ...
                               'best value %s'], result.iterations, result.evaluations, ...
                              number_text(result.value));
        case 4
            message = sprintf('matrix not positive definite at column %d', detail.index);
        otherwise
            message = detail.reason;
    end
    err.message = message;
end

function finish(err, outputs)
    % Only a C status in the one-output form raises an exception.
    if outputs < 2
        error(['ricemath:optimsmall:' err.kind_name], '%s', err.message);
    end
end

function text = number_text(value)
    % Choose the shortest significant-digit text that round-trips in the result type.
    for digits = 1:17
        text = sprintf('%.*g', digits, double(value));
        parsed = cast(str2double(text), class(value));
        if strcmp(num2hex(parsed), num2hex(value))
            return
        end
    end
end
