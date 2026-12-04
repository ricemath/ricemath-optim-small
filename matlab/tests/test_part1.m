function test_part1()
    % TEST_PART1  Octave tests of the MEX gateway and the generated wrappers, part 1.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Expected bits come from one Rust run: xtol_abs = 2^-26, ftol_rel = f64 eps.
%! o = ricemath.optimsmall.options_default();
%! assert(typecast(o.xtol_abs, 'uint64'), bitshift(uint64(997), 52));
%! assert(typecast(o.ftol_rel, 'uint64'), bitshift(uint64(971), 52));
%! s = ricemath.optimsmall.options_default('single');
%! assert(typecast(s.ftol_rel, 'uint32'), bitshift(uint32(104), 23));
%!test
%! % Work lengths of the Rust formulas: 25, 18 and lm(5,2) = 34.
%! assert(ricemath.optimsmall.nelder_mead_work_len(3), 25);
%! assert(ricemath.optimsmall.powell_work_len(3), 18);
%! assert(ricemath.optimsmall.lm_work_len(5, 2), 34);
%! assert(ricemath.optimsmall.nelder_mead_work_len([1 2 3; 4 5 6]), [7 15 25; 37 51 67]);
%!error <invalid_input> ricemath.optimsmall.nelder_mead_work_len(1.5)
%!test
%! root = fullfile(fileparts(which('test_part1')), '..', '..');
%! text = fileread(fullfile(root, 'Cargo.toml'));
%! tok = regexp(text, 'version\s*=\s*"([^"]+)"', 'tokens', 'once');
%! assert(ricemath.optimsmall.version(), tok{1});
%! gen = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
%! [status, out] = system(['python3 -I ', gen, ' --list']);
%! names = strsplit(strtrim(out), "\n");
%! assert(status, 0);
%! wrap = fullfile(root, 'matlab', 'generated', '+ricemath', '+optimsmall');
%! for k = 1:numel(names)
%!   assert(exist(fullfile(wrap, [names{k}, '.m']), 'file'), 2);
%! end
%! assert(sort(ricemath_optimsmall_mex('functions')), sort(names));
