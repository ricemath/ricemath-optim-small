function test_errors()
    % TEST_ERRORS  C statuses have throwing and two-output forms in both precisions.
    %   Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given each fixture error kind, when called in either form, then details agree.
%! for cls = {'double', 'single'}
%!   cast = str2func(cls{1}); o = ricemath.optimsmall.options_default(cls{1});
%!   o.max_evals = cast(1);
%!   calls = {@() ricemath.optimsmall.cholesky_factor(cast([1; 2]), 2), ...
%!            @() ricemath.optimsmall.golden(@(x) NaN, cast(0), cast(1), o), ...
%!            @() ricemath.optimsmall.golden(@(x) cast(1000), cast(0), cast(4), o), ...
%!            @() ricemath.optimsmall.cholesky_factor(cast(-1), 1)};
%!   kinds = {'invalid_input', 'non_finite_value', 'iteration_limit', ...
%!            'not_positive_definite'};
%!   for k = 1:numel(calls)
%!     [r, err] = calls{k}(); assert(isempty(r)); assert(err.kind_name, kinds{k});
%!     assert(mod(err.status, 256), k); assert(isfield(err, 'reason')); caught = false;
%!     try
%!       calls{k}();
%!     catch thrown
%!       caught = true; assert(thrown.identifier, ['ricemath:optimsmall:' kinds{k}]);
%!       assert(thrown.message, err.message);
%!     end
%!     assert(caught);
%!     fields = {'field', 'found', 'best', 'index'};
%!     assert(isfield(err, fields{k}));
%!     if k == 3
%!       assert(~isempty(regexp(err.message, 'best value 1000$', 'once')));
%!     end
%!   end
%! end
%!test
%! % Given success, when two outputs are requested, then the error is empty.
%! [r, err] = ricemath.optimsmall.cholesky_factor(4, 1); assert(r, 2); assert(isempty(err));
