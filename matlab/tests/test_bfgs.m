% TEST_BFGS  BFGS and L-BFGS: the reference minimizers of tests/data/bfgs.tsv and invalid input.
%
%   Copyright (c) 2026 Kevin J. Rice

%!function [v, g] = quad(x)
%!  n = numel(x);
%!  v = 0;
%!  g = zeros(n, 1);
%!  for i = 1:n
%!    ax = 0;
%!    for j = 1:n
%!      if i == j
%!        ax = ax + (9 + i) * x(j);
%!      else
%!        ax = ax + (1 / (1 + abs(i - j))) * x(j);
%!      end
%!    end
%!    b = (1 - 2 * (mod(i - 1, 2) == 1)) * i / 3;
%!    g(i) = ax - b;
%!    v = v + x(i) * (0.5 * ax - b);
%!  end
%!endfunction
%!function o = opts(gtol)
%!  o = ricemath.optimsmall.options_default();
%!  o.xtol_abs = 0;
%!  o.xtol_rel = 0;
%!  o.ftol_abs = 0;
%!  o.ftol_rel = 0;
%!  o.gtol = gtol;
%!endfunction
%!function rows = reference()
%!  here = fileparts(which('run_tests'));
%!  lines = strsplit(fileread(fullfile(here, '..', '..', 'tests', 'data', 'bfgs.tsv')), "\n");
%!  rows = {};
%!  for k = 2:numel(lines)
%!    if isempty(lines{k}) || lines{k}(1) == '#'
%!      continue
%!    end
%!    c = strsplit(lines{k}, "\t");
%!    if strcmp(c{2}, 'quadratic')
%!      rows{end + 1} = {str2double(c{3}), str2double(strsplit(c{4}, ','))'};
%!    end
%!  end
%!endfunction
%!test
%! % Given the reference rows, when bfgs and lbfgs run, then the minimizer is within 1e-9.
%! o = opts(1e-11);
%! rows = reference();
%! assert(numel(rows) > 0);
%! for k = 1:numel(rows)
%!   n = rows{k}{1};
%!   r = ricemath.optimsmall.bfgs(@quad, zeros(n, 1), o);
%!   assert(r.x, rows{k}{2}, 1e-9);
%!   r = ricemath.optimsmall.lbfgs(@quad, zeros(n, 1), 40, o);
%!   assert(r.x, rows{k}{2}, 1e-9);
%! end
%!test
%! % Given no gradient, when bfgs_fd runs, then the n = 5 reference minimizer is within 1e-6.
%! o = opts(1e-6);
%! rows = reference();
%! for k = 1:numel(rows)
%!   if rows{k}{1} == 5
%!     r = ricemath.optimsmall.bfgs_fd(@(x) quad(x), zeros(5, 1), o);
%!     assert(r.x, rows{k}{2}, 1e-6);
%!   end
%! end
%!test
%! % Given an empty start point or a callback error, then the error does not cross the C call.
%! o = opts(1e-8);
%! assert(ricemath.optimsmall.bfgs_work_len(2), 18);
%! assert(ricemath.optimsmall.bfgs_fd_work_len(2), 20);
%! assert(ricemath.optimsmall.lbfgs_work_len(2, 5), 42);
%! caught = false;
%! try
%!   ricemath.optimsmall.bfgs(@quad, zeros(0, 1), o);
%! catch err
%!   caught = strcmp(err.identifier, 'ricemath:optimsmall:invalid_input');
%! end
%! assert(caught);
%! caught = false;
%! try
%!   ricemath.optimsmall.bfgs(@(x) error('user:sentinel', 'kept'), [1; 2], o);
%! catch err
%!   caught = strcmp(err.identifier, 'user:sentinel');
%! end
%! assert(caught);
