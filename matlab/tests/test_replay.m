function test_replay()
    % TEST_REPLAY  Replay native R rows through the public MATLAB wrappers.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_OPTIM_SMALL_RESULTS');
    assert(~isempty(path), 'RICEMATH_OPTIM_SMALL_RESULTS must name native results');
    base = strsplit(strtrim(fileread(path)), '\n');
    root = fullfile(fileparts(which('test_replay')), '..', '..');
    command = ['nice -n 10 cargo run --offline --locked -j 2 --quiet --manifest-path "' ...
               fullfile(root, 'Cargo.toml') '" -p ricemath-optim-small-wasm ' ...
               '--example fixture_results -- --details'];
    [status, text] = system(command);
    assert(status, 0);
    lines = strsplit(strtrim(text), '\n');
    evaluator = callbacks(root);
    assert(numel(lines) >= numel(base));
    assert(strcmp(base{end}, sprintf('END %d', numel(base) - 1)));
    differences = {};
    seen = [];
    count = 0;
    started = tic();
    for k = 1:numel(lines)
        row = strsplit(lines{k}, '\t', 'collapsedelimiters', false);
        if ~strcmp(row{1}, 'R')
            continue
        end
        if k < numel(base)
            assert(strncmp(lines{k}, base{k}, numel(base{k})));
        end
        count = count + 1;
        id = str2double(row{3});
        [name, args, evaluations] = arguments(id, decode(row{5}), row{4}, row{2}, evaluator);
        seen(end + 1) = id;
        try
            compare(row, name, args, evaluations);
        catch err
            differences{end + 1} = sprintf('line %d, %s: %s', k, name, err.message);
        end
    end
    fprintf('MATLAB replay: %d lines, %d differences, %.3f seconds\n', ...
            count, numel(differences), toc(started));
    for k = 1:min(10, numel(differences))
        fprintf('%s\n', differences{k});
    end
    assert(strcmp(lines{end}, sprintf('END %d', count)), 'R count differs from END');
    assert(count > 0 && isempty(differences), 'Native replay differs');
    assert(all(ismember(0:32, seen)), 'Bound fixture function has no line');
end

function compare(row, name, args, evaluations)
    % Compare statuses, present detail fields and all result bits including NaNs.
    [r, err] = feval(['ricemath.optimsmall.' name], args{:});
    status = str2double(row{7});
    if status == 0
        assert(isempty(err));
        values = flatten(r, name);
        if any(strcmp(name, {'gradient_fd', 'jacobian_fd', 'gradient_richardson', 'hessian_fd'}))
            values = [evaluations(); values];
        end
    else
        assert(isempty(r));
        assert(err.status, status);
        field = row{8};
        if strcmp(field, '-')
            field = '';
        end
        assert(err.field, field);
        assert(err.set, str2double(row{9}));
        fields = {'expected', 'found', 'index', 'expected_value', 'found_value'};
        for k = 1:5
            assert(isfield(err, fields{k}), logical(bitget(err.set, k)));
            if bitget(err.set, k)
                if k < 4
                    assert(err.(fields{k}), uint64(str2double(row{9 + k})));
                else
                    assert(num2hex(err.(fields{k})), row{9 + k});
                end
            end
        end
        assert(err.reason, row{15});
        values = [];
        if status == 3
            values = flatten(err.best, name);
        end
    end
    if strcmp(name, 'cholesky_rank1_update') && status == 0
        expected = decode(row{6});
        expected = expected(1:numel(r));
    else
        expected = decode(row{6});
    end
    if strcmp(name, 'derivative_richardson') && status == 0
        values = [values; evaluations()];
    end
    actual = num2hex(double(values(:)));
    expected = num2hex(expected);
    assert(isequal(size(actual), size(expected)), 'result lengths differ');
    if ~isequal(actual, expected)
        index = find(any(actual ~= expected, 2), 1);
        error('bits at %d: %s != %s', index, actual(index, :), expected(index, :));
    end
end

function v = decode(text)
    % A dash is absence; conversion through hex2num preserves all 64 bits.
    v = [];
    if ~strcmp(text, '-')
        v = hex2num(char(strsplit(text, ',')));
    end
end

function v = flatten(r, name)
    % Wire order: numeric metadata precedes vector results in the native protocol.
    if ~isstruct(r)
        v = double(r(:));
        return
    end
    if strcmp(name, 'bracket_min')
        fields = {'a', 'b', 'c', 'fa', 'fb', 'fc', 'evaluations'};
    elseif strcmp(name, 'options_default')
        fields = {'xtol_abs', 'xtol_rel', 'ftol_abs', 'ftol_rel', 'gtol', ...
                  'max_iter', 'max_evals'};
    elseif any(strcmp(name, {'golden', 'brent_min'}))
        fields = {'x', 'value', 'lo', 'hi', 'iterations', 'evaluations', 'stop'};
    else
        fields = {'value', 'iterations', 'evaluations', 'jacobians', 'stop', 'x'};
    end
    v = [];
    for k = 1:numel(fields)
        v = [v; double(r.(fields{k})(:))];
    end
end

function [name, args, evaluations] = arguments(id, a, problem, precision, evaluator)
    % Translate the stable native argument protocol to generated wrapper signatures.
    names = {'golden', 'brent_min', 'bracket_min', 'cholesky_factor', ...
             'cholesky_solve', 'covariance', 'gradient_fd', 'jacobian_fd', ...
             'nelder_mead', 'powell', 'levenberg_marquardt', 'levenberg_marquardt_fd', ...
             'nelder_mead_work_len', 'powell_work_len', 'lm_work_len', ...
             'gradient_richardson', 'derivative_richardson', 'hessian_fd', ...
             'cholesky_logdet', 'cholesky_inverse', 'cholesky_rank1_update', ...
             'covariance_unscaled', 'standard_errors', 'correlation', ...
             'levenberg_marquardt_weighted', 'lm_robust_work_len', ...
             'levenberg_marquardt_robust', 'nelder_mead_bounded', 'powell_bounded', ...
             'options_default', 'error_kind', 'error_kind_name', 'version'};
    name = names{id + 1};
    cls = 'double';
    if strcmp(precision, 'f32')
        cls = 'single';
    end
    a = feval(cls, a);
    calls = 0;
    fun = @Invoke;
    res = @Residual;
    evaluations = @Count;
    jac = @(x) evaluator(problem, 2, double(x), isa(x, 'single'), rows_of(problem) * numel(x));
    if id <= 2
        args = {fun, a(2), a(3), options(a(4:10))};
    elseif any(id == [8 9])
        args = {fun, a(9:end), options(a(2:8))};
    elseif any(id == [6 15 17])
        args = {fun, a(2:end)};
    elseif id == 7
        n = double(a(2));
        args = {res, a(3:2 + n), a(3 + n:end)};
    elseif id == 10
        args = {res, jac, a(11:end), double(a(3)), options(a(4:10))};
    elseif id == 11
        args = {res, a(10:end), double(a(2)), options(a(3:9))};
    elseif any(id == [4 20])
        n = double(a(2));
        args = {a(3:2 + n), double(a(1)), a(3 + n:end)};
    elseif any(id == [5 21])
        first = 3 + double(id == 5);
        args = {a(first:end), double(a(1)), double(a(2))};
        if id == 5
            args{end + 1} = a(3);
        end
    elseif any(id == [12 13 14 25 30 31])
        args = num2cell(double(a));
    elseif id == 24
        n = double(a(4));
        args = {res, jac, a(5:4 + n), a(12 + n:end), double(a(3)), ...
                options(a(5 + n:11 + n))};
    elseif id == 26
        args = {res, jac, double(a(4)), a(5), a(13:end), double(a(3)), options(a(6:12))};
    elseif any(id == [27 28])
        n = double(a(9));
        m = double(a(10 + n));
        args = {fun, a(10:9 + n), a(11 + n:10 + n + m), a(11 + n + m:end), ...
                options(a(2:8))};
    elseif id == 29
        args = {cls};
    elseif id == 32
        args = {};
    elseif id == 16
        args = {fun, a(2)};
    else
        args = {a(2:end), double(a(1))};
    end

    function n = Count()
        n = calls;
    end

    function y = Invoke(x)
        calls = calls + 1;
        y = evaluator(problem, 0, double(x), isa(x, 'single'), 1);
    end

    function y = Residual(x)
        calls = calls + 1;
        y = evaluator(problem, 1, double(x), isa(x, 'single'), rows_of(problem));
    end

end

function o = options(a)
    % The first five fields round to the selected precision, counts remain integers.
    fields = {'xtol_abs', 'xtol_rel', 'ftol_abs', 'ftol_rel', 'gtol', 'max_iter', 'max_evals'};
    o = cell2struct(num2cell(a), fields, 1);
end

function m = rows_of(p)
    % The native problem definitions fix residual dimensions.
    names = {'rosen_ls', 'exp_fit', 'quad_fit', 'circle'};
    counts = [2 8 6 6];
    m = counts(strcmp(p, names));
end

function evaluator = callbacks(root)
    % Compile only problem arithmetic: no solver is called by the reference callbacks.
    folder = tempname(fullfile(root, 'target'));
    mkdir(folder);
    source = fileread(fullfile(root, 'wasm', 'examples', 'fixture_results.rs'));
    at = strfind(source, 'fn count(');
    source = source(1:at(1) - 1);
    source = strrep(source, 'use ricemath_optim_small::{Float, Options};', ...
                    'use ricemath_optim_small::Float;');
    source = strrep(source, ...
                    'use ricemath_optim_small_wasm::{FUNCTION_NAMES, Fault, call};', '');
    source = [source native_source()];
    write_source(fullfile(folder, 'callback.rs'), source);
    write_source(fullfile(folder, 'callback.c'), mex_source());
    command = ['nice -n 10 cargo build --offline --locked -j 2 --message-format=json ' ...
               '--manifest-path "' fullfile(root, 'Cargo.toml') '" -p ricemath-optim-small'];
    [status, text] = system(command);
    assert(status == 0, text);
    records = strsplit(strtrim(text), '\n');
    links = '';
    core = '';
    for k = 1:numel(records)
        record = jsondecode(records{k});
        if ~isfield(record, 'filenames')
            continue
        end
        for j = 1:numel(record.filenames)
            file = record.filenames{j};
            if ~isempty(regexp(file, '[.]rlib$', 'once'))
                links = [links ' -L dependency="' fileparts(file) '"'];
                if strcmp(record.target.name, 'ricemath_optim_small')
                    core = file;
                end
            end
        end
    end
    assert(~isempty(core));
    command = ['TMPDIR="' folder '" nice -n 10 rustc --edition=2024 --crate-type=cdylib ' ...
               links ' --extern ricemath_optim_small="' core '" "' ...
               fullfile(folder, 'callback.rs') '" -o "' fullfile(folder, 'libcallback.so') '"'];
    [status, text] = system(command);
    assert(status == 0, text);
    command = ['TMPDIR="' folder '" mkoctfile --mex "' fullfile(folder, 'callback.c') ...
               '" -L"' folder '" -lcallback -Wl,-rpath,"' folder '" -o "' ...
               fullfile(folder, 'replay_callback.mex') '"'];
    [status, text] = system(command);
    assert(status == 0, text);
    addpath(folder);
    evaluator = @replay_callback;
end

function write_source(path, source)
    % These temporary compiler inputs contain problem definitions, never fixture values.
    file = fopen(path, 'w');
    assert(file >= 0);
    cleanup = onCleanup(@() fclose(file));
    fprintf(file, '%s', source);
end

function source = native_source()
    % The reference evaluator uses the crate's libm Float operations, never its solvers.
    source = strjoin({ ...
                      'fn evaluate<T: Float>(p: &str, mode: u32, x: &[f64], out: &mut [f64]) {' ...
                      ' let x: Vec<T> = x.iter().map(|v| T::from_f64(*v)).collect();' ...
                      ' let mut y = vec![T::ZERO; out.len()];' ...
                      ' match mode { 1 => resid(p, &x, &mut y), 2 => jac(p, &x, &mut y),' ...
                      ' _ => y[0] = if x.len()==1 {scalar(p,x[0])} else {nvar(p,&x)} }' ...
                      ' for (a,b) in out.iter_mut().zip(y) { *a=b.to_f64(); }' ...
                      '}' ...
                      '#[unsafe(no_mangle)]' ...
                      'pub unsafe extern "C" fn replay(p: *const core::ffi::c_char, mode: u32,' ...
                      ' single: i32, x: *const f64, n: usize, out: *mut f64, m: usize) {' ...
                      ' // SAFETY: the gateway owns the C string and both arrays.' ...
                      ' let p = unsafe { core::ffi::CStr::from_ptr(p).to_str().unwrap() };' ...
                      ' // SAFETY: x and out have n and m elements, owned by the gateway.' ...
                      ' let (x,out) = unsafe { (std::slice::from_raw_parts(x,n),'  ...
                      ' std::slice::from_raw_parts_mut(out,m)) };' ...
                      ' if single != 0 {evaluate::<f32>(p,mode,x,out)}' ...
                      ' else {evaluate::<f64>(p,mode,x,out)}' ...
                      '}'}, newline);
end

function source = mex_source()
    % This temporary MEX adapter passes doubles to the precision-aware Rust evaluator.
    source = strjoin({ ...
                      '#include "mex.h"' ...
                      '#include <stdint.h>' ...
                      'extern void replay(const char*,uint32_t,int,const double*,' ...
                      '                   size_t,double*,size_t);' ...
                      'void mexFunction(int nlhs,mxArray **out,int nrhs,const mxArray **in) {' ...
                      ' (void)nlhs; (void)nrhs; char *p=mxArrayToString(in[0]);' ...
                      ' size_t n=mxGetNumberOfElements(in[2]), m=(size_t)mxGetScalar(in[4]);' ...
                      ' out[0]=mxCreateDoubleMatrix(m,1,mxREAL);' ...
                      ' replay(p,(uint32_t)mxGetScalar(in[1]),(int)mxGetScalar(in[3]),' ...
                      ' mxGetPr(in[2]),n,mxGetPr(out[0]),m); mxFree(p);' ...
                      '}'}, newline);
end

%!test
%! % Given R lines, when replayed, then statuses, result bits and detail fields agree.
%! test_replay();
%!test
%! % Given no results variable, when replay starts, then its failure names the variable.
%! saved = getenv('RICEMATH_OPTIM_SMALL_RESULTS');
%! unwind_protect
%!   unsetenv('RICEMATH_OPTIM_SMALL_RESULTS');
%!   fail('test_replay()', 'RICEMATH_OPTIM_SMALL_RESULTS');
%! unwind_protect_cleanup
%!   setenv('RICEMATH_OPTIM_SMALL_RESULTS', saved);
%! end_unwind_protect
