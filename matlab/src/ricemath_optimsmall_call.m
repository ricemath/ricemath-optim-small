function result = ricemath_optimsmall_call(name, varargin)
    % RICEMATH_OPTIMSMALL_CALL  Call one function of the C library through the MEX gateway.
    %   RESULT = ricemath_optimsmall_call(NAME, ARG1, ...) checks the arguments, converts them
    %   to double, and calls the gateway. A trailing 'single' or 'double' selects the f32 or
    %   the f64 export; a single input selects the f32 export. The wrappers of
    %   ricemath.optimsmall call this function.
    %
    %   Errors: ricemath:optimsmall:invalid_input for an argument that is not a real numeric
    %   array; ricemath:optimsmall:<kind name> for a C status.
    %
    %   Copyright (c) 2026 Kevin J. Rice

    use_single = 0;
    args = varargin;
    if ~isempty(args) && ischar(args{end})
        if ~any(strcmp(args{end}, {'single', 'double'}))
            error('ricemath:optimsmall:invalid_input', '%s: class must be single or double', name);
        end
        use_single = double(strcmp(args{end}, 'single'));
        args(end) = [];
    end
    for k = 1:numel(args)
        value = args{k};
        if ~(isnumeric(value) || islogical(value)) || ~isreal(value)
            error('ricemath:optimsmall:invalid_input', '%s: real numeric arrays expected', name);
        end
        if isa(value, 'single')
            use_single = 1;
        end
        args{k} = double(value);
    end
    result = ricemath_optimsmall_mex('call', name, use_single, args{:});
end
