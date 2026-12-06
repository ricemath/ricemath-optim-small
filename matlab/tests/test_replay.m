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
    assert(numel(lines), numel(base));
    differences = {};
    seen = [];
    count = 0;
    started = tic();
    for k = 1:numel(lines)
        row = strsplit(lines{k}, '\t', 'collapsedelimiters', false);
        if ~strcmp(row{1}, 'R')
            continue
        end
        assert(strncmp(lines{k}, base{k}, numel(base{k})));
        count = count + 1;
        id = str2double(row{3});
        [name, args, evaluations] = arguments(id, decode(row{5}), row{4}, row{2});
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
    assert(all(ismember([0:11 18:23], seen)), 'Bound fixture function has no line');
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
    actual = num2hex(double(values(:)));
    expected = num2hex(decode(row{6}));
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

function [name, args, evaluations] = arguments(id, a, problem, precision)
    % Translate the stable native argument protocol to generated wrapper signatures.
    names = {'golden', 'brent_min', 'bracket_min', 'cholesky_factor', ...
             'cholesky_solve', 'covariance', 'gradient_fd', 'jacobian_fd', ...
             'nelder_mead', 'powell', 'levenberg_marquardt', 'levenberg_marquardt_fd', ...
             'nelder_mead_work_len', 'powell_work_len', 'lm_work_len', ...
             'gradient_richardson', 'derivative_richardson', 'hessian_fd', ...
             'cholesky_logdet', 'cholesky_inverse', 'cholesky_rank1_update', ...
             'covariance_unscaled', 'standard_errors', 'correlation'};
    name = names{id + 1};
    cls = 'double';
    if strcmp(precision, 'f32')
        cls = 'single';
    end
    a = feval(cls, a);
    calls = 0;
    fun = @ObjectiveCounted;
    res = @ResidualCounted;
    evaluations = @Count;
    jac = @(x) jacobian(problem, x);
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
    elseif any(id == [12 13 14])
        args = num2cell(double(a));
    elseif id == 16
        args = {fun, a(2)};
    else
        args = {a(2:end), double(a(1))};
    end

    function n = Count()
        n = calls;
    end

    function y = ObjectiveCounted(x)
        calls = calls + 1;
        y = objective(problem, x);
    end

    function y = ResidualCounted(x)
        calls = calls + 1;
        y = residual(problem, x);
    end

end

function o = options(a)
    % The first five fields round to the selected precision, counts remain integers.
    fields = {'xtol_abs', 'xtol_rel', 'ftol_abs', 'ftol_rel', 'gtol', 'max_iter', 'max_evals'};
    o = cell2struct(num2cell(a), fields, 1);
end

function y = objective(p, x)
    % Match the native problem definitions and their arithmetic order.
    c = @(v) cast(v, class(x));
    z = [x(:); c([NaN; NaN; NaN])];
    a = z(1);
    switch p
        case 'parabola'
            y = (a - c(2)) * (a - c(2));
        case 'cosine'
            y = cos(a);
        case 'exp_lin'
            y = exp(a) - c(2) * a;
        case 'recip'
            y = a + c(1) / a;
        case 'offset'
            y = c(1000) + (a - c(0.3)) * (a - c(0.3));
        case 'far'
            y = (a - c(1000.25)) * (a - c(1000.25));
        case 'edge'
            y = a;
        otherwise
            y = multivariate(p, x);
    end
end

function y = multivariate(p, x)
    % Multivariate definitions share the native arithmetic order.
    c = @(v) cast(v, class(x));
    z = [x(:); c([NaN; NaN; NaN])];
    a = z(1);
    b = z(2);
    d = z(3);
    switch p
        case 'sphere3'
            y = (a - c(1))^2 + (b + c(2))^2 + (d - c(0.5))^2;
        case 'rosenbrock'
            y = c(100) * ((b - a * a) * (b - a * a)) + (c(1) - a) * (c(1) - a);
        case 'beale'
            u = c(1.5) - a + a * b;
            v = c(2.25) - a + a * (b * b);
            w = c(2.625) - a + a * (b * b * b);
            y = u * u + v * v + w * w;
        case 'booth'
            u = a + c(2) * b - c(7);
            v = c(2) * a + b - c(5);
            y = u * u + v * v;
        case 'ellipse4'
            y = c(0);
            weights = c([1 10 100 1000]);
            centers = c([1 -1 2 0.5]);
            for k = 1:4
                y = y + weights(k) * ((x(k) - centers(k)) * (x(k) - centers(k)));
            end
        case 'far2'
            y = (a - c(100.5)) * (a - c(100.5)) + c(2) * ((b + c(50.25)) * (b + c(50.25)));
        case 'offset2'
            y = c(100) + ((a - c(0.5)) * (a - c(0.5)) + (b - c(0.25)) * (b - c(0.25)));
        otherwise
            y = c(NaN);
    end
end

function r = residual(p, x)
    % Constants and operation order are the native producer's problem definitions.
    c = @(v) cast(v, class(x));
    switch p
        case 'rosen_ls'
            r = [c(10) * (x(2) - x(1) * x(1)); c(1) - x(1)];
        case 'exp_fit'
            t = c((0:7)');
            r = x(1) * exp(x(2) * t) - c([2.05; 1.18; 0.75; 0.43; 0.29; 0.15; 0.10; 0.06]);
        case 'quad_fit'
            t = c((0:5)');
            r = x(1) + t .* (x(2) + t * x(3)) - c([1.1; 1.9; 3.2; 4.8; 7.1; 9.9]);
        case 'circle'
            points = c([4 2.1; 3.1 4.2; 1 5; -1.9 2.9; -2.1 0.8; 1.2 -1]);
            dx = points(:, 1) - x(1);
            dy = points(:, 2) - x(2);
            r = sqrt(dx .* dx + dy .* dy) - x(3);
        otherwise
            r = c(NaN);
    end
end

function j = jacobian(p, x)
    % Return the Jacobian as a row-major column vector for the C ABI.
    c = @(v) cast(v, class(x));
    switch p
        case 'rosen_ls'
            j = c([-20 * x(1); 10; -1; 0]);
        case 'exp_fit'
            t = c((0:7)');
            e = exp(x(2) * t);
            j = reshape([e x(1) * t .* e]', [], 1);
        case 'quad_fit'
            t = c((0:5)');
            j = reshape([c(ones(6, 1)) t t .* t]', [], 1);
        case 'circle'
            points = c([4 2.1; 3.1 4.2; 1 5; -1.9 2.9; -2.1 0.8; 1.2 -1]);
            dx = points(:, 1) - x(1);
            dy = points(:, 2) - x(2);
            d = sqrt(dx .* dx + dy .* dy);
            j = reshape([-dx ./ d -dy ./ d -c(ones(6, 1))]', [], 1);
        otherwise
            j = c(NaN);
    end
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
