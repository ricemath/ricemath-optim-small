% EXAMPLE  Typical calls of the ricemath.optimsmall functions, with fixed output text.
%
%   Copyright (c) 2026 Kevin J. Rice
o = ricemath.optimsmall.options_default();
g = ricemath.optimsmall.golden(@(x) (x - 1)^2, -3, 4, o);
fprintf('golden x = %.12g\n', g.x);
l = ricemath.optimsmall.cholesky_factor([4; 2; 2; 3], 2);
fprintf('cholesky_factor = %.12g %.12g %.12g %.12g\n', l);
s = ricemath.optimsmall.cholesky_solve(l, 2, [2; 5]);
fprintf('cholesky_solve = %.12g %.12g\n', s);
d = ricemath.optimsmall.gradient_fd(@(x) sum(x .^ 2), [1; 2]);
fprintf('gradient_fd = %.12g %.12g\n', d);
[r, err] = ricemath.optimsmall.cholesky_factor(-1, 1);
fprintf('error: empty = %d, kind = %s\n', isempty(r), err.kind_name);
