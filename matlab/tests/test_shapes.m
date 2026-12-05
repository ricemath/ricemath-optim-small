function test_shapes()
    % TEST_SHAPES  Slice outputs and callbacks retain the C library contracts.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!test
%! p = "ricemath.optimsmall.";
%! o = ricemath.optimsmall.options_default();
%! cases = {"cholesky_factor", {4, 1}, 2; ...
%!          "cholesky_solve", {2, 1, 4}, 1; ...
%!          "cholesky_logdet", {1, 1}, 0; ...
%!          "cholesky_inverse", {2, 1}, 0.25; ...
%!          "cholesky_rank1_update", {3, 1, 4}, 5; ...
%!          "covariance", {[1; 1], 2, 1, 1}, 1 - eps / 2; ...
%!          "covariance_unscaled", {[1; 1], 2, 1}, 0.5 - eps / 4; ...
%!          "standard_errors", {4, 1}, 2; ...
%!          "correlation", {4, 1}, 1; ...
%!          "gradient_fd", {@(x) sum(x.^2), 0}, 0; ...
%!          "gradient_richardson", {@(x) sum(x.^2), 0}, 0; ...
%!          "derivative_richardson", {@(x) x.^2, 0}, 0; ...
%!          "hessian_fd", {@(x) sum(x.^2), 0}, 2; ...
%!          "jacobian_fd", {@(x) x, 0, 0}, 1};
%! % Expected bits: one direct run of the Rust functions through the C ABI.
%! for k = 1:rows(cases)
%!   y = feval([p cases{k, 1}], cases{k, 2}{:});
%!   assert(num2hex(y(1)), num2hex(cases{k, 3}));
%!   assert(columns(y), 1);
%! end
%! names = {"golden", "bracket_min", "brent_min"};
%! bits = {"3c49b31efb130e3d", "3ff0000000000000", "3910000000000000"};
%! for k = 1:numel(names)
%!   name = names(k);
%!   y = feval([p name{1}], @(x) x.^2, -1, 1, o);
%!   field = "value";
%!   if strcmp(name{1}, "bracket_min"), field = "fb"; end
%!   assert(num2hex(y.(field)), bits{k});
%! end
%! for name = {"nelder_mead", "powell", "nelder_mead_bounded", "powell_bounded"}
%!   args = {@(x) sum(x.^2), 0};
%!   if ~isempty(strfind(name{1}, "bounded")), args = [args {-1, 1}]; end
%!   y = feval([p name{1}], args{:}, o);
%!   assert(num2hex(y.value), num2hex(0));
%!   assert(size(y.x), [1 1]);
%! end
%! for name = {"levenberg_marquardt", "levenberg_marquardt_fd", ...
%!              "levenberg_marquardt_weighted", "levenberg_marquardt_robust"}
%!   args = {@(x) x};
%!   if ~strcmp(name{1}, "levenberg_marquardt_fd"), args{end+1} = @(x) 1; end
%!   if strcmp(name{1}, "levenberg_marquardt_weighted"), args{end+1} = 1; end
%!   if strcmp(name{1}, "levenberg_marquardt_robust"), args = [args {0, 1}]; end
%!   y = feval([p name{1}], args{:}, 0, 1, o);
%!   assert(num2hex(y.value), num2hex(0));
%! end

%!test
%! try
%!   ricemath.optimsmall.cholesky_factor([1; 2], 2);
%!   error("test:missing", "bad length accepted");
%! catch err
%!   assert(err.identifier, "ricemath:optimsmall:invalid_input");
%! end

%!test
%! try
%!   ricemath.optimsmall.golden(@(x) error("user:sentinel", "kept"), -1, 1, ...
%!                              ricemath.optimsmall.options_default());
%!   error("test:missing", "callback error was lost");
%! catch err
%!   assert(err.identifier, "user:sentinel");
%! end

%!test
%! y = ricemath.optimsmall.cholesky_solve(single([2 0 0 3]), 2, single([4 9]));
%! assert(isa(y, "single") && isequal(y, single([1; 1])));
%! for fun = {@(x) [1; 2], @(x) 1i}
%!   try
%!     ricemath.optimsmall.gradient_fd(fun{1}, [0; 0]);
%!     error("test:missing", "invalid callback accepted");
%!   catch err
%!     assert(err.identifier, "ricemath:optimsmall:callback");
%!   end
%! end
