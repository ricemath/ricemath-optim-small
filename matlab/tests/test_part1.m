function test_part1()
    % TEST_PART1  Octave tests of the MEX gateway and the generated wrappers, part 1.
    %   Run by run_tests; the tests are the %!test blocks below.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Expected bits come from the Rust defaults: xtol_abs = sqrt(eps) = 2^-26, ftol_rel = eps.
%! o = ricemath.optimsmall.options_default();
%! assert(typecast(o.xtol_abs, 'uint64'), bitshift(uint64(997), 52));
%! assert(typecast(o.ftol_rel, 'uint64'), bitshift(uint64(971), 52));
%! assert([o.max_iter, o.max_evals], [10000, 100000]);

%!test
%! % The f32 export gives single fields; ftol_rel is the f32 epsilon 2^-23.
%! o = ricemath.optimsmall.options_default('single');
%! assert(class(o.ftol_rel), 'single');
%! assert(typecast(o.ftol_rel, 'uint32'), bitshift(uint32(104), 23));

%!test
%! % Work lengths of the Rust formulas: (3+1)*3+(3+1)+3*3 = 25, 3*3+3*3 = 18, lm(5,2) = 34.
%! assert(typecast(ricemath.optimsmall.nelder_mead_work_len(3), 'uint64'), typecast(25, 'uint64'));
%! assert(typecast(ricemath.optimsmall.powell_work_len(3), 'uint64'), typecast(18, 'uint64'));
%! assert(typecast(ricemath.optimsmall.lm_work_len(5, 2), 'uint64'), typecast(34, 'uint64'));
%! assert(ricemath.optimsmall.error_kind(257), 1);

%!test
%! % Broadcast: the shape of the array input is kept; a scalar input is repeated.
%! r = ricemath.optimsmall.nelder_mead_work_len([1 2 3; 4 5 6]);
%! assert(r, [7 15 25; 37 51 67]);
%! r = ricemath.optimsmall.lm_work_len(5, [1; 2; 3]);
%! assert(r, [20; 34; 52]);

%!test
%! id = '';
%! try
%!   ricemath.optimsmall.nelder_mead_work_len(1.5);
%! catch err
%!   id = err.identifier;
%! end
%! assert(id, 'ricemath:optimsmall:invalid_input');

%!test
%! text = fileread(fullfile(fileparts(which('test_part1')), '..', '..', 'Cargo.toml'));
%! tok = regexp(text, 'version\s*=\s*"([^"]+)"', 'tokens', 'once');
%! assert(ricemath.optimsmall.version(), tok{1});

%!test
%! root = fullfile(fileparts(which('test_part1')), '..', '..');
%! tool = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
%! [status, out] = system(['python3 -I ', tool, ' --list']);
%! assert(status, 0);
%! names = strsplit(strtrim(out), "\n");
%! assert(numel(names) > 0);
%! for k = 1:numel(names)
%!   file = fullfile(root, 'matlab', 'generated', '+ricemath', '+optimsmall', [names{k}, '.m']);
%!   assert(exist(file, 'file'), 2);
%! end
%! assert(sort(ricemath_optimsmall_mex('functions')), sort(names));
