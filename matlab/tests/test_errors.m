function test_errors()
    % TEST_ERRORS  C statuses have throwing and two-output forms in both precisions.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given each fixture error kind, when called in either form, then details agree.
%! for cls = {'double', 'single'}
%!   cast = str2func(cls{1});
%!   o = ricemath.optimsmall.options_default(cls{1});
%!   o.max_evals = cast(1);
%!   calls = {@() ricemath.optimsmall.cholesky_factor(cast([1; 2]), 2), ...
%!            @() ricemath.optimsmall.golden(@(x) NaN, cast(0), cast(1), o), ...
%!            @() ricemath.optimsmall.golden(@(x) (x-2).^2, cast(0), cast(4), o), ...
%!            @() ricemath.optimsmall.cholesky_factor(cast(-1), 1)};
%!   kinds = {'invalid_input', 'non_finite_value', 'iteration_limit', ...
%!            'not_positive_definite'};
%!   for k = 1:numel(calls)
%!     [r, err] = calls{k}();
%!     assert(isempty(r));
%!     assert(err.kind_name, kinds{k});
%!     assert(mod(err.status, 256), k);
%!     assert(isfield(err, 'field') && isfield(err, 'reason'));
%!     caught = false;
%!     try
%!       calls{k}();
%!     catch thrown
%!       caught = true;
%!       assert(thrown.identifier, ['ricemath:optimsmall:' kinds{k}]);
%!       assert(thrown.message, err.message);
%!     end
%!     assert(caught);
%!     if k == 1
%!       assert(~isfield(err, 'expected') && ~isfield(err, 'found'));
%!       assert(err.message, ['invalid input ' err.field ': ' err.reason]);
%!     elseif k == 2
%!       message = sprintf('non-finite function value at the start (%d evaluations)', err.found);
%!       assert(err.message, message);
%!     elseif k == 3
%!       assert(~isempty(strfind(err.message, 'limit reached after')));
%!     else
%!       assert(err.index, uint64(0));
%!       assert(err.message, 'matrix not positive definite at column 0');
%!     end
%!   end
%! end
%!test
%! % Given success, when two outputs are requested, then the error is empty.
%! [r, err] = ricemath.optimsmall.cholesky_factor(4, 1);
%! assert(r, 2); assert(isempty(err));
