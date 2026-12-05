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
    for k = 1:numel(args)
        if ~(isnumeric(args{k}) || islogical(args{k})) || ~isreal(args{k})
            error(id, '%s: real numeric arrays expected', name);
        end
        use_single = use_single || isa(args{k}, 'single');
        args{k} = double(args{k});
    end
    result = ricemath_optimsmall_mex('call', name, double(use_single), args{:});
end
