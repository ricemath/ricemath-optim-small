function result = ricemath_optimsmall_call(name, varargin)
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
        result = ricemath_optimsmall_mex('call', name, double(use_single), args{:});
    catch err
        for k = 1:numel(checks)
            checks{k}();
        end
        rethrow(err);
    end
    for k = 1:numel(checks)
        checks{k}();
    end
end
