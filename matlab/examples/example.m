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
d = ricemath.optimsmall.gradient_fd(@(x) sum(x .* x), [1; 2]);
fprintf('gradient_fd = %.12g %.12g\n', d);
[r, err] = ricemath.optimsmall.cholesky_factor(-1, 1);
fprintf('error: empty = %d, kind = %s\n', isempty(r), err.kind_name);
p = [2; 1.5; log(10); 0.1];
v = ricemath.optimsmall.curve_value(0, p, 10);
fprintf('curve_value = %.12g\n', v);
x = ricemath.optimsmall.curve_inverse(0, p, 1.05);
fprintf('curve_inverse = %.12g\n', x);
h = ricemath.optimsmall.curve_half_response(0, p);
fprintf('curve_half_response = %.12g\n', h);
[r, err] = ricemath.optimsmall.curve_value(9, p, 10);
fprintf('curve error: empty = %d, kind = %s\n', isempty(r), err.kind_name);
n = ricemath.optimsmall.nnls([1; 0; 1; 1; 1; 2], 3, 2, [4; 2; 1]);
fprintf('nnls x = %.12g %.12g\n', n.x);
fprintf('nnls free_count = %d\n', n.free_count);
[r, err] = ricemath.optimsmall.nnls([1; 0; 1; 1; 1; 2], 3, 2, [4; 2]);
fprintf('nnls error: empty = %d, kind = %s\n', isempty(r), err.kind_name);
