% TEST_ODR  Fits with errors in x and y: the york case of tests/data/odr.tsv and invalid input.
%
%   Copyright (c) 2026 Kevin J. Rice

%!function f = york()
%!  here = fileparts(which('run_tests'));
%!  lines = strsplit(fileread(fullfile(here, '..', '..', 'tests', 'data', 'odr.tsv')), "\n");
%!  f = struct();
%!  for k = 2:numel(lines)
%!    c = strsplit(lines{k}, "\t");
%!    if numel(c) == 3 && strcmp(c{1}, 'york') && lines{k}(1) ~= '#'
%!      f.(c{2}) = str2double(strsplit(c{3}, ','))';
%!    end
%!  end
%!endfunction
%!function o = tight()
%!  o = ricemath.optimsmall.options_default();
%!  o.xtol_abs = 1e-14;
%!  o.xtol_rel = 1e-14;
%!  o.ftol_abs = 0;
%!  o.ftol_rel = 1e-15;
%!  o.gtol = 1e-15;
%!  o.max_iter = 200;
%!  o.max_evals = 100000;
%!endfunction
%!test
%! % Given the york data, when odr_fit_model runs the line, then s and beta match the reference.
%! f = york();
%! r = ricemath.optimsmall.odr_fit_model(0, 10, f.x, f.y, f.sx, f.sy, f.start, ...
%!                                        zeros(10, 1), zeros(4, 1), tight());
%! assert(r.s, f.s, 1e-6 * f.s);
%! assert(r.beta, f.beta, 1e-6);
%! assert(r.dof, 8);
%!test
%! % Given the parameter count, when odr_work_len runs, then a positive length is returned.
%! assert(ricemath.optimsmall.odr_work_len(10, 2, 1, 1) > 0);
%!test
%! % Given too many parameters, when odr_fit_model runs, then invalid_input is raised.
%! f = york();
%! caught = false;
%! try
%!   ricemath.optimsmall.odr_fit_model(0, 10, f.x, f.y, f.sx, f.sy, ones(40, 1), ...
%!                                     zeros(10, 1), zeros(1600, 1), tight());
%! catch err
%!   caught = strcmp(err.identifier, 'ricemath:optimsmall:invalid_input');
%! end
%! assert(caught);
