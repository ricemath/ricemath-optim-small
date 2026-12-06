function test_replay()
    % TEST_REPLAY  Replay native R rows through the public MATLAB wrappers.
    %   Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_OPTIM_SMALL_RESULTS');
    assert(~isempty(path), 'RICEMATH_OPTIM_SMALL_RESULTS must name native results');
    started = tic();
    base = strsplit(strtrim(fileread(path)), '\n');
    root = fullfile(fileparts(which('test_replay')), '..', '..');
    cargo = ['nice -n 10 cargo run --offline --locked -j 2 --quiet --manifest-path "' ...
             fullfile(root, 'Cargo.toml') '" -p ricemath-optim-small-wasm ' ...
             '--example fixture_results -- '];
    text = run([cargo '--details']);
    lines = strsplit(strtrim(text), '\n');
    evaluator = callbacks(root, cargo);
    assert(numel(lines) >= numel(base));
    assert(strcmp(base{end}, sprintf('END %d', numel(base) - 1)));
    differences = {};
    seen = zeros(33, 2);
    for k = 1:numel(lines)
        row = strsplit(lines{k}, '\t', 'collapsedelimiters', false);
        if ~strcmp(row{1}, 'R')
            continue
        end
        if k < numel(base)
            assert(strncmp(lines{k}, base{k}, numel(base{k})));
        end
        id = str2double(row{3});
        name = row{16};
        [args, evaluations] = arguments(id, decode(row{5}), row{4}, row{2}, evaluator);
        seen(id + 1, 1 + strcmp(row{2}, 'f32')) = 1;
        try
            compare(row, name, args, evaluations);
        catch err
            differences{end + 1} = sprintf('line %d, %s: %s', k, name, err.message);
        end
    end
    count = numel(lines) - 1;
    fprintf('MATLAB replay: %d lines, %d differences, %.3f seconds\n', ...
            count, numel(differences), toc(started));
    for k = 1:min(10, numel(differences))
        fprintf('%s\n', differences{k});
    end
    assert(strcmp(lines{end}, sprintf('END %d', count)), 'R count differs from END');
    assert(count > 0 && isempty(differences), 'Native replay differs');
    assert(all(seen(:)), 'Bound function has no line in one precision');
end

function compare(row, name, args, evaluations)
    [r, err] = feval(['ricemath.optimsmall.' name], args{:});
    status = str2double(row{7});
    if status == 0
        assert(isempty(err));
        values = flatten(r);
        if any(strcmp(name, {'gradient_fd', 'jacobian_fd', 'gradient_richardson', 'hessian_fd'}))
            values = [evaluations(); values];
        end
    else
        assert(isempty(r));
        assert(err.status, status);
        assert(err.field, strrep(row{8}, '-', ''));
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
            values = flatten(err.best);
        end
    end
    expected = decode(row{6});
    if strcmp(name, 'cholesky_rank1_update') && status == 0
        % The native protocol includes v, which the wrapper uses only as scratch.
        expected = expected(1:numel(r));
    end
    if strcmp(name, 'derivative_richardson') && status == 0
        values = [values; evaluations()];
    end
    assert(num2hex(double(values(:))), num2hex(expected));
end

function v = decode(text)
    v = [];
    if ~strcmp(text, '-')
        v = hex2num(char(strsplit(text, ',')));
    end
end

function v = flatten(r)
    if isstruct(r)
        r = cell2mat(cellfun(@(v) double(v(:)), struct2cell(r), 'UniformOutput', false));
    end
    v = double(r(:));
end

function [args, evaluations] = arguments(id, a, problem, precision, evaluator)
    classes = {'double', 'single'};
    cls = classes{1 + strcmp(precision, 'f32')};
    a = feval(cls, a);
    calls = 0;
    fun = @(x) Invoke(x, 0, 1);
    res = @(x) Invoke(x, 1, rows_of(problem));
    evaluations = @Count;
    jac = @(x) evaluator(problem, 2, double(x), isa(x, 'single'), rows_of(problem) * numel(x));
    % Each wire ID selects one public signature; shared signatures share a builder.
    route = [1 1 1 14 7 8 3 4 2 2 5 6 9 9 9 3 3 3 14 14 7 8 14 14 10 9 11 12 12 13 9 9 9];
    builders = {@() {fun, a(2), a(3), options(a(4:10))}, ...
                @() {fun, a(9:end), options(a(2:8))}, @() {fun, a(2:end)}, ...
                @() {res, a(3:2 + double(a(2))), a(3 + double(a(2)):end)}, ...
                @() {res, jac, a(11:end), double(a(3)), options(a(4:10))}, ...
                @() {res, a(10:end), double(a(2)), options(a(3:9))}, ...
                @() {a(3:2 + double(a(2))), double(a(1)), a(3 + double(a(2)):end)}, ...
                @() covariance_arguments(a, id), @() num2cell(double(a)), ...
                @() {res, jac, a(5:4 + double(a(4))), a(12 + double(a(4)):end), ...
                     double(a(3)), options(a(5 + double(a(4)):11 + double(a(4))))}, ...
                @() {res, jac, double(a(4)), a(5), a(13:end), double(a(3)), options(a(6:12))}, ...
                @() bounded_arguments(a, fun), @() {cls}, @() {a(2:end), double(a(1))}};
    args = builders{route(id + 1)}();

    function n = Count()
        n = calls;
    end

    function y = Invoke(x, mode, m)
        calls = calls + 1;
        y = evaluator(problem, mode, double(x), isa(x, 'single'), m);
    end

end

function args = covariance_arguments(a, id)
    args = {a(3 + double(id == 5):end), double(a(1)), double(a(2))};
    if id == 5
        args{end + 1} = a(3);
    end
end

function args = bounded_arguments(a, fun)
    n = double(a(9));
    m = double(a(10 + n));
    args = {fun, a(10:9 + n), a(11 + n:10 + n + m), a(11 + n + m:end), options(a(2:8))};
end

function o = options(a)
    fields = {'xtol_abs', 'xtol_rel', 'ftol_abs', 'ftol_rel', 'gtol', 'max_iter', 'max_evals'};
    o = cell2struct(num2cell(a), fields, 1);
end

function m = rows_of(p)
    names = {'rosen_ls', 'exp_fit', 'quad_fit', 'circle'};
    counts = [2 8 6 6];
    m = counts(strcmp(p, names));
end

function evaluator = callbacks(root, cargo)
    folder = tempname(fullfile(root, 'target'));
    mkdir(folder);
    write_source(fullfile(folder, 'callback.rs'), run([cargo '--callback-source']));
    write_source(fullfile(folder, 'callback.c'), mex_source());
    records = strsplit(strtrim(run(['nice -n 10 cargo build --offline --locked -j 2 ' ...
                                    '--message-format=json --manifest-path "' ...
                                    fullfile(root, 'Cargo.toml') ...
                                    '" -p ricemath-optim-small'])), '\n');
    for k = 1:numel(records)
        record = jsondecode(records{k});
        if isfield(record, 'target') && strcmp(record.target.name, 'ricemath_optim_small')
            core = record.filenames{1};
        end
    end
    command = ['TMPDIR="' folder '" nice -n 10 rustc --edition=2024 --crate-type=cdylib ' ...
               '-L dependency="' fileparts(core) ...
               '" --extern ricemath_optim_small="' ...
               core '" "' ...
               fullfile(folder, 'callback.rs') '" -o "' fullfile(folder, 'libcallback.so') '"'];
    run(command);
    command = ['TMPDIR="' folder '" mkoctfile --mex "' fullfile(folder, 'callback.c') ...
               '" -L"' folder '" -lcallback -Wl,-rpath,"' folder '" -o "' ...
               fullfile(folder, 'replay_callback.mex') '"'];
    run(command);
    addpath(folder);
    evaluator = @replay_callback;
end

function text = run(command)
    [status, text] = system(command);
    assert(status == 0, ['Native command failed: ' text]);
end

function write_source(path, source)
    file = fopen(path, 'w');
    assert(file >= 0);
    cleanup = onCleanup(@() fclose(file));
    fprintf(file, '%s', source);
end

function source = mex_source()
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
%! cleanup = onCleanup(@() setenv('RICEMATH_OPTIM_SMALL_RESULTS', saved));
%! unsetenv('RICEMATH_OPTIM_SMALL_RESULTS');
%! fail('test_replay()', 'RICEMATH_OPTIM_SMALL_RESULTS');
