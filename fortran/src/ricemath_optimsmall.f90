!> Fortran binding of the C library in capi/ (header capi/include/ricemath_optimsmall.h).
!>
!> The module declares the C types and every function (double and, with _f32, single precision) with iso_c_binding.
!> Every function returns an integer status (0 is success); a failure never stops the process.
!> Callbacks are procedures with bind(C); pass them with c_funloc.
module ricemath_optimsmall
  use, intrinsic :: iso_c_binding
  implicit none
  private

  integer(c_int32_t), parameter, public :: RM_OK = 0, RM_INVALID_INPUT = 1, RM_NON_FINITE_VALUE = 2, &
    RM_ITERATION_LIMIT = 3, RM_NOT_POSITIVE_DEFINITE = 4, RM_NULL_POINTER = 5, RM_PANIC = 6, &
    RM_UNKNOWN_ERROR = 7

  type, bind(C), public :: rm_options
    real(c_double) :: xtol_abs, xtol_rel, ftol_abs, ftol_rel, gtol
    integer(c_int32_t) :: max_iter, max_evals
  end type rm_options

  type, bind(C), public :: rm_scalar
    real(c_double) :: x, value, lo, hi
    integer(c_int32_t) :: iterations, evaluations, stop
  end type rm_scalar

  type, bind(C), public :: rm_bracket
    real(c_double) :: a, b, c, fa, fb, fc
    integer(c_int32_t) :: evaluations
  end type rm_bracket

  type, bind(C), public :: rm_minimum
    real(c_double) :: value
    integer(c_int32_t) :: iterations, evaluations, jacobians, stop
  end type rm_minimum

  type, bind(C), public :: rm_options_f32
    real(c_float) :: xtol_abs, xtol_rel, ftol_abs, ftol_rel, gtol
    integer(c_int32_t) :: max_iter, max_evals
  end type rm_options_f32

  type, bind(C), public :: rm_scalar_f32
    real(c_float) :: x, value, lo, hi
    integer(c_int32_t) :: iterations, evaluations, stop
  end type rm_scalar_f32

  type, bind(C), public :: rm_bracket_f32
    real(c_float) :: a, b, c, fa, fb, fc
    integer(c_int32_t) :: evaluations
  end type rm_bracket_f32

  type, bind(C), public :: rm_minimum_f32
    real(c_float) :: value
    integer(c_int32_t) :: iterations, evaluations, jacobians, stop
  end type rm_minimum_f32

  type, bind(C), public :: rm_error_detail
    integer(c_int32_t) :: code
    integer(c_int32_t) :: set
    integer(c_int64_t) :: expected, found, index
    real(c_double) :: expected_value, found_value
    character(kind=c_char) :: field(32)
    character(kind=c_char) :: reason(128)
  end type rm_error_detail

  type, bind(C), public :: rm_odr
    real(c_double) :: s, scale
    integer(c_int64_t) :: dof
    integer(c_int32_t) :: iterations, evaluations, stop
  end type rm_odr

  type, bind(C), public :: rm_odr_f32
    real(c_float) :: s, scale
    integer(c_int64_t) :: dof
    integer(c_int32_t) :: iterations, evaluations, stop
  end type rm_odr_f32


  abstract interface
    function rm_fn1(x, ctx) bind(C) result(r)
      import :: c_double, c_ptr
      real(c_double), value :: x
      type(c_ptr), value :: ctx
      real(c_double) :: r
    end function rm_fn1
    function rm_fn_n(x, n, ctx) bind(C) result(r)
      import :: c_double, c_ptr, c_size_t
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: n
      type(c_ptr), value :: ctx
      real(c_double) :: r
    end function rm_fn_n
    subroutine rm_fn_vec(x, n, out, out_len, ctx) bind(C)
      import :: c_double, c_ptr, c_size_t
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: n
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: ctx
    end subroutine rm_fn_vec
    function rm_fn1_f32(x, ctx) bind(C) result(r)
      import :: c_float, c_ptr
      real(c_float), value :: x
      type(c_ptr), value :: ctx
      real(c_float) :: r
    end function rm_fn1_f32
    function rm_fn_n_f32(x, n, ctx) bind(C) result(r)
      import :: c_float, c_ptr, c_size_t
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: n
      type(c_ptr), value :: ctx
      real(c_float) :: r
    end function rm_fn_n_f32
    subroutine rm_fn_vec_f32(x, n, out, out_len, ctx) bind(C)
      import :: c_float, c_ptr, c_size_t
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: n
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: ctx
    end subroutine rm_fn_vec_f32
    function rm_fn_grad(x, n, g, ctx) bind(C) result(r)
      import :: c_double, c_ptr, c_size_t
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: n
      real(c_double), intent(inout) :: g(*)
      type(c_ptr), value :: ctx
      real(c_double) :: r
    end function rm_fn_grad
    function rm_fn_grad_f32(x, n, g, ctx) bind(C) result(r)
      import :: c_float, c_ptr, c_size_t
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: n
      real(c_float), intent(inout) :: g(*)
      type(c_ptr), value :: ctx
      real(c_float) :: r
    end function rm_fn_grad_f32
  end interface
  public :: rm_fn1, rm_fn_n, rm_fn_vec, rm_fn1_f32, rm_fn_n_f32, rm_fn_vec_f32, rm_fn_grad, rm_fn_grad_f32

  interface
    function rm_optimsmall_error_kind(code) bind(C, name="rm_optimsmall_error_kind") result(r)
      import :: c_int32_t
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: r
    end function
    function c_error_kind_name(code) bind(C, name="rm_optimsmall_error_kind_name") result(r)
      import :: c_int32_t, c_ptr
      integer(c_int32_t), value :: code
      type(c_ptr) :: r
    end function
    function c_version() bind(C, name="rm_optimsmall_version") result(r)
      import :: c_ptr
      type(c_ptr) :: r
    end function

    function rm_options_default(out, detail) bind(C, name="rm_optimsmall_options_default") result(r)
      import :: c_int32_t, rm_options, rm_error_detail
      type(rm_options), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function

    function rm_golden(f, ctx, a, b, options, out, detail) bind(C, name="rm_optimsmall_golden") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_double, rm_options, rm_scalar, rm_error_detail
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a, b
      type(rm_options), intent(in) :: options
      type(rm_scalar), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_brent_min(f, ctx, a, b, options, out, detail) bind(C, name="rm_optimsmall_brent_min") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_double, rm_options, rm_scalar, rm_error_detail
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a, b
      type(rm_options), intent(in) :: options
      type(rm_scalar), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_bracket_min(f, ctx, a, b, options, out, detail) bind(C, name="rm_optimsmall_bracket_min") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_double, rm_options, rm_bracket, rm_error_detail
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: a, b
      type(rm_options), intent(in) :: options
      type(rm_bracket), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function

    function rm_cholesky_factor(a, a_len, n, detail) bind(C, name="rm_optimsmall_cholesky_factor") result(r)
      import :: c_int32_t, c_double, c_size_t, rm_error_detail
      real(c_double), intent(inout) :: a(*)
      integer(c_size_t), value :: a_len, n
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_cholesky_solve(l, l_len, n, b, b_len, detail) bind(C, name="rm_optimsmall_cholesky_solve") result(r)
      import :: c_int32_t, c_double, c_size_t, rm_error_detail
      real(c_double), intent(in) :: l(*)
      integer(c_size_t), value :: l_len, n
      real(c_double), intent(inout) :: b(*)
      integer(c_size_t), value :: b_len
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_cholesky_logdet(l, l_len, n, out, detail) bind(C, name="rm_optimsmall_cholesky_logdet") result(r)
      import :: c_int32_t, c_double, c_size_t, rm_error_detail
      real(c_double), intent(in) :: l(*)
      integer(c_size_t), value :: l_len, n
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_cholesky_inverse(l, l_len, n, out, out_len, detail) bind(C, name="rm_optimsmall_cholesky_inverse") result(r)
      import :: c_int32_t, c_double, c_size_t, rm_error_detail
      real(c_double), intent(in) :: l(*)
      integer(c_size_t), value :: l_len, n
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_cholesky_rank1_update(l, l_len, n, v, v_len, detail) &
        bind(C, name="rm_optimsmall_cholesky_rank1_update") result(r)
      import :: c_int32_t, c_double, c_size_t, rm_error_detail
      real(c_double), intent(inout) :: l(*)
      integer(c_size_t), value :: l_len, n
      real(c_double), intent(inout) :: v(*)
      integer(c_size_t), value :: v_len
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function

    function rm_covariance(jac, jac_len, m, n, cost, cov, cov_len, work, work_len, detail) &
        bind(C, name="rm_optimsmall_covariance") result(r)
      import :: c_int32_t, c_double, c_size_t, rm_error_detail
      real(c_double), intent(in) :: jac(*)
      integer(c_size_t), value :: jac_len, m, n
      real(c_double), value :: cost
      real(c_double), intent(inout) :: cov(*), work(*)
      integer(c_size_t), value :: cov_len, work_len
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_covariance_unscaled(jac, jac_len, m, n, cov, cov_len, work, work_len, detail) &
        bind(C, name="rm_optimsmall_covariance_unscaled") result(r)
      import :: c_int32_t, c_double, c_size_t, rm_error_detail
      real(c_double), intent(in) :: jac(*)
      integer(c_size_t), value :: jac_len, m, n
      real(c_double), intent(inout) :: cov(*), work(*)
      integer(c_size_t), value :: cov_len, work_len
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_standard_errors(cov, cov_len, n, se, se_len, detail) bind(C, name="rm_optimsmall_standard_errors") result(r)
      import :: c_int32_t, c_double, c_size_t, rm_error_detail
      real(c_double), intent(in) :: cov(*)
      integer(c_size_t), value :: cov_len, n
      real(c_double), intent(inout) :: se(*)
      integer(c_size_t), value :: se_len
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_correlation(cov, cov_len, n, corr, corr_len, detail) bind(C, name="rm_optimsmall_correlation") result(r)
      import :: c_int32_t, c_double, c_size_t, rm_error_detail
      real(c_double), intent(in) :: cov(*)
      integer(c_size_t), value :: cov_len, n
      real(c_double), intent(inout) :: corr(*)
      integer(c_size_t), value :: corr_len
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function

    function rm_gradient_fd(f, ctx, x, x_len, g, g_len, evals, detail) bind(C, name="rm_optimsmall_gradient_fd") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_double, c_size_t, rm_error_detail
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), intent(inout) :: x(*), g(*)
      integer(c_size_t), value :: x_len, g_len
      integer(c_int32_t), intent(out) :: evals
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_gradient_richardson(f, ctx, x, x_len, g, g_len, evals, detail) &
        bind(C, name="rm_optimsmall_gradient_richardson") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_double, c_size_t, rm_error_detail
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), intent(inout) :: x(*), g(*)
      integer(c_size_t), value :: x_len, g_len
      integer(c_int32_t), intent(out) :: evals
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_derivative_richardson(f, ctx, x, out, evals, detail) &
        bind(C, name="rm_optimsmall_derivative_richardson") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_double, rm_error_detail
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      integer(c_int32_t), intent(out) :: evals
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_hessian_fd(f, ctx, x, x_len, hess, hess_len, evals, detail) bind(C, name="rm_optimsmall_hessian_fd") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_double, c_size_t, rm_error_detail
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), intent(inout) :: x(*), hess(*)
      integer(c_size_t), value :: x_len, hess_len
      integer(c_int32_t), intent(out) :: evals
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_jacobian_fd(f, ctx, x, x_len, r0, r0_len, jac, jac_len, work, work_len, evals, detail) &
        bind(C, name="rm_optimsmall_jacobian_fd") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_double, c_size_t, rm_error_detail
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), intent(inout) :: x(*)
      real(c_double), intent(in) :: r0(*)
      real(c_double), intent(inout) :: jac(*), work(*)
      integer(c_size_t), value :: x_len, r0_len, jac_len, work_len
      integer(c_int32_t), intent(out) :: evals
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function

    function rm_nelder_mead(f, ctx, x, x_len, options, work, work_len, out, detail) &
        bind(C, name="rm_optimsmall_nelder_mead") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_double, c_size_t, rm_options, rm_minimum, rm_error_detail
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len
      type(rm_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_minimum), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_powell(f, ctx, x, x_len, options, work, work_len, out, detail) &
        bind(C, name="rm_optimsmall_powell") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_double, c_size_t, rm_options, rm_minimum, rm_error_detail
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len
      type(rm_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_minimum), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_nelder_mead_bounded(f, ctx, x, x_len, lower, lower_len, upper, upper_len, options, work, work_len, &
        out, detail) bind(C, name="rm_optimsmall_nelder_mead_bounded") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_double, c_size_t, rm_options, rm_minimum, rm_error_detail
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), intent(in) :: lower(*), upper(*)
      integer(c_size_t), value :: lower_len, upper_len
      type(rm_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_minimum), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_powell_bounded(f, ctx, x, x_len, lower, lower_len, upper, upper_len, options, work, work_len, &
        out, detail) bind(C, name="rm_optimsmall_powell_bounded") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_double, c_size_t, rm_options, rm_minimum, rm_error_detail
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), intent(in) :: lower(*), upper(*)
      integer(c_size_t), value :: lower_len, upper_len
      type(rm_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_minimum), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function

    function rm_levenberg_marquardt(residual, jacobian, ctx, x, x_len, m, options, work, work_len, out, detail) &
        bind(C, name="rm_optimsmall_levenberg_marquardt") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_double, c_size_t, rm_options, rm_minimum, rm_error_detail
      type(c_funptr), value :: residual, jacobian
      type(c_ptr), value :: ctx
      real(c_double), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len, m
      type(rm_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_minimum), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_levenberg_marquardt_fd(residual, ctx, x, x_len, m, options, work, work_len, out, detail) &
        bind(C, name="rm_optimsmall_levenberg_marquardt_fd") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_double, c_size_t, rm_options, rm_minimum, rm_error_detail
      type(c_funptr), value :: residual
      type(c_ptr), value :: ctx
      real(c_double), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len, m
      type(rm_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_minimum), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_levenberg_marquardt_weighted(residual, jacobian, ctx, weights, weights_len, x, x_len, m, options, &
        work, work_len, out, detail) bind(C, name="rm_optimsmall_levenberg_marquardt_weighted") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_double, c_size_t, rm_options, rm_minimum, rm_error_detail
      type(c_funptr), value :: residual, jacobian
      type(c_ptr), value :: ctx
      real(c_double), intent(in) :: weights(*)
      integer(c_size_t), value :: weights_len
      real(c_double), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len, m
      type(rm_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_minimum), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_levenberg_marquardt_robust(residual, jacobian, ctx, loss, f_scale, x, x_len, m, options, &
        work, work_len, out, detail) bind(C, name="rm_optimsmall_levenberg_marquardt_robust") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_double, c_size_t, rm_options, rm_minimum, rm_error_detail
      type(c_funptr), value :: residual, jacobian
      type(c_ptr), value :: ctx
      integer(c_int32_t), value :: loss
      real(c_double), value :: f_scale
      real(c_double), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len, m
      type(rm_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_minimum), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function

    function rm_options_default_f32(out, detail) bind(C, name="rm_optimsmall_options_default_f32") result(r)
      import :: c_int32_t, rm_options_f32, rm_error_detail
      type(rm_options_f32), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function

    function rm_golden_f32(f, ctx, a, b, options, out, detail) bind(C, name="rm_optimsmall_golden_f32") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_float, rm_options_f32, rm_scalar_f32, rm_error_detail
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: a, b
      type(rm_options_f32), intent(in) :: options
      type(rm_scalar_f32), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_brent_min_f32(f, ctx, a, b, options, out, detail) bind(C, name="rm_optimsmall_brent_min_f32") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_float, rm_options_f32, rm_scalar_f32, rm_error_detail
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: a, b
      type(rm_options_f32), intent(in) :: options
      type(rm_scalar_f32), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_bracket_min_f32(f, ctx, a, b, options, out, detail) bind(C, name="rm_optimsmall_bracket_min_f32") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_float, rm_options_f32, rm_bracket_f32, rm_error_detail
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: a, b
      type(rm_options_f32), intent(in) :: options
      type(rm_bracket_f32), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function

    function rm_cholesky_factor_f32(a, a_len, n, detail) bind(C, name="rm_optimsmall_cholesky_factor_f32") result(r)
      import :: c_int32_t, c_float, c_size_t, rm_error_detail
      real(c_float), intent(inout) :: a(*)
      integer(c_size_t), value :: a_len, n
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_cholesky_solve_f32(l, l_len, n, b, b_len, detail) bind(C, name="rm_optimsmall_cholesky_solve_f32") result(r)
      import :: c_int32_t, c_float, c_size_t, rm_error_detail
      real(c_float), intent(in) :: l(*)
      integer(c_size_t), value :: l_len, n
      real(c_float), intent(inout) :: b(*)
      integer(c_size_t), value :: b_len
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_cholesky_logdet_f32(l, l_len, n, out, detail) bind(C, name="rm_optimsmall_cholesky_logdet_f32") result(r)
      import :: c_int32_t, c_float, c_size_t, rm_error_detail
      real(c_float), intent(in) :: l(*)
      integer(c_size_t), value :: l_len, n
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_cholesky_inverse_f32(l, l_len, n, out, out_len, detail) bind(C, &
        name="rm_optimsmall_cholesky_inverse_f32") result(r)
      import :: c_int32_t, c_float, c_size_t, rm_error_detail
      real(c_float), intent(in) :: l(*)
      integer(c_size_t), value :: l_len, n
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_cholesky_rank1_update_f32(l, l_len, n, v, v_len, detail) &
        bind(C, name="rm_optimsmall_cholesky_rank1_update_f32") result(r)
      import :: c_int32_t, c_float, c_size_t, rm_error_detail
      real(c_float), intent(inout) :: l(*)
      integer(c_size_t), value :: l_len, n
      real(c_float), intent(inout) :: v(*)
      integer(c_size_t), value :: v_len
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function

    function rm_covariance_f32(jac, jac_len, m, n, cost, cov, cov_len, work, work_len, detail) &
        bind(C, name="rm_optimsmall_covariance_f32") result(r)
      import :: c_int32_t, c_float, c_size_t, rm_error_detail
      real(c_float), intent(in) :: jac(*)
      integer(c_size_t), value :: jac_len, m, n
      real(c_float), value :: cost
      real(c_float), intent(inout) :: cov(*), work(*)
      integer(c_size_t), value :: cov_len, work_len
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_covariance_unscaled_f32(jac, jac_len, m, n, cov, cov_len, work, work_len, detail) &
        bind(C, name="rm_optimsmall_covariance_unscaled_f32") result(r)
      import :: c_int32_t, c_float, c_size_t, rm_error_detail
      real(c_float), intent(in) :: jac(*)
      integer(c_size_t), value :: jac_len, m, n
      real(c_float), intent(inout) :: cov(*), work(*)
      integer(c_size_t), value :: cov_len, work_len
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_standard_errors_f32(cov, cov_len, n, se, se_len, detail) bind(C, &
        name="rm_optimsmall_standard_errors_f32") result(r)
      import :: c_int32_t, c_float, c_size_t, rm_error_detail
      real(c_float), intent(in) :: cov(*)
      integer(c_size_t), value :: cov_len, n
      real(c_float), intent(inout) :: se(*)
      integer(c_size_t), value :: se_len
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_correlation_f32(cov, cov_len, n, corr, corr_len, detail) bind(C, name="rm_optimsmall_correlation_f32") result(r)
      import :: c_int32_t, c_float, c_size_t, rm_error_detail
      real(c_float), intent(in) :: cov(*)
      integer(c_size_t), value :: cov_len, n
      real(c_float), intent(inout) :: corr(*)
      integer(c_size_t), value :: corr_len
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function

    function rm_gradient_fd_f32(f, ctx, x, x_len, g, g_len, evals, detail) bind(C, &
        name="rm_optimsmall_gradient_fd_f32") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_float, c_size_t, rm_error_detail
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), intent(inout) :: x(*), g(*)
      integer(c_size_t), value :: x_len, g_len
      integer(c_int32_t), intent(out) :: evals
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_gradient_richardson_f32(f, ctx, x, x_len, g, g_len, evals, detail) &
        bind(C, name="rm_optimsmall_gradient_richardson_f32") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_float, c_size_t, rm_error_detail
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), intent(inout) :: x(*), g(*)
      integer(c_size_t), value :: x_len, g_len
      integer(c_int32_t), intent(out) :: evals
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_derivative_richardson_f32(f, ctx, x, out, evals, detail) &
        bind(C, name="rm_optimsmall_derivative_richardson_f32") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_float, rm_error_detail
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      integer(c_int32_t), intent(out) :: evals
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_hessian_fd_f32(f, ctx, x, x_len, hess, hess_len, evals, detail) bind(C, &
        name="rm_optimsmall_hessian_fd_f32") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_float, c_size_t, rm_error_detail
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), intent(inout) :: x(*), hess(*)
      integer(c_size_t), value :: x_len, hess_len
      integer(c_int32_t), intent(out) :: evals
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_jacobian_fd_f32(f, ctx, x, x_len, r0, r0_len, jac, jac_len, work, work_len, evals, detail) &
        bind(C, name="rm_optimsmall_jacobian_fd_f32") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_float, c_size_t, rm_error_detail
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), intent(inout) :: x(*)
      real(c_float), intent(in) :: r0(*)
      real(c_float), intent(inout) :: jac(*), work(*)
      integer(c_size_t), value :: x_len, r0_len, jac_len, work_len
      integer(c_int32_t), intent(out) :: evals
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function

    function rm_nelder_mead_f32(f, ctx, x, x_len, options, work, work_len, out, detail) &
        bind(C, name="rm_optimsmall_nelder_mead_f32") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_float, c_size_t, rm_options_f32, rm_minimum_f32, rm_error_detail
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len
      type(rm_options_f32), intent(in) :: options
      real(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_minimum_f32), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_powell_f32(f, ctx, x, x_len, options, work, work_len, out, detail) &
        bind(C, name="rm_optimsmall_powell_f32") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_float, c_size_t, rm_options_f32, rm_minimum_f32, rm_error_detail
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len
      type(rm_options_f32), intent(in) :: options
      real(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_minimum_f32), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_nelder_mead_bounded_f32(f, ctx, x, x_len, lower, lower_len, upper, upper_len, options, work, work_len, &
        out, detail) bind(C, name="rm_optimsmall_nelder_mead_bounded_f32") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_float, c_size_t, rm_options_f32, rm_minimum_f32, rm_error_detail
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), intent(in) :: lower(*), upper(*)
      integer(c_size_t), value :: lower_len, upper_len
      type(rm_options_f32), intent(in) :: options
      real(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_minimum_f32), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_powell_bounded_f32(f, ctx, x, x_len, lower, lower_len, upper, upper_len, options, work, work_len, &
        out, detail) bind(C, name="rm_optimsmall_powell_bounded_f32") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_float, c_size_t, rm_options_f32, rm_minimum_f32, rm_error_detail
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), intent(in) :: lower(*), upper(*)
      integer(c_size_t), value :: lower_len, upper_len
      type(rm_options_f32), intent(in) :: options
      real(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_minimum_f32), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function

    function rm_levenberg_marquardt_f32(residual, jacobian, ctx, x, x_len, m, options, work, work_len, out, detail) &
        bind(C, name="rm_optimsmall_levenberg_marquardt_f32") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_float, c_size_t, rm_options_f32, rm_minimum_f32, rm_error_detail
      type(c_funptr), value :: residual, jacobian
      type(c_ptr), value :: ctx
      real(c_float), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len, m
      type(rm_options_f32), intent(in) :: options
      real(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_minimum_f32), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_levenberg_marquardt_fd_f32(residual, ctx, x, x_len, m, options, work, work_len, out, detail) &
        bind(C, name="rm_optimsmall_levenberg_marquardt_fd_f32") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_float, c_size_t, rm_options_f32, rm_minimum_f32, rm_error_detail
      type(c_funptr), value :: residual
      type(c_ptr), value :: ctx
      real(c_float), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len, m
      type(rm_options_f32), intent(in) :: options
      real(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_minimum_f32), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_levenberg_marquardt_weighted_f32(residual, jacobian, ctx, weights, weights_len, x, x_len, m, options, &
        work, work_len, out, detail) bind(C, name="rm_optimsmall_levenberg_marquardt_weighted_f32") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_float, c_size_t, rm_options_f32, rm_minimum_f32, rm_error_detail
      type(c_funptr), value :: residual, jacobian
      type(c_ptr), value :: ctx
      real(c_float), intent(in) :: weights(*)
      integer(c_size_t), value :: weights_len
      real(c_float), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len, m
      type(rm_options_f32), intent(in) :: options
      real(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_minimum_f32), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_levenberg_marquardt_robust_f32(residual, jacobian, ctx, loss, f_scale, x, x_len, m, options, &
        work, work_len, out, detail) bind(C, name="rm_optimsmall_levenberg_marquardt_robust_f32") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_float, c_size_t, rm_options_f32, rm_minimum_f32, rm_error_detail
      type(c_funptr), value :: residual, jacobian
      type(c_ptr), value :: ctx
      integer(c_int32_t), value :: loss
      real(c_float), value :: f_scale
      real(c_float), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len, m
      type(rm_options_f32), intent(in) :: options
      real(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_minimum_f32), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function

    function rm_nelder_mead_work_len(n) bind(C, name="rm_optimsmall_nelder_mead_work_len") result(r)
      import :: c_size_t
      integer(c_size_t), value :: n
      integer(c_size_t) :: r
    end function
    function rm_powell_work_len(n) bind(C, name="rm_optimsmall_powell_work_len") result(r)
      import :: c_size_t
      integer(c_size_t), value :: n
      integer(c_size_t) :: r
    end function
    function rm_lm_work_len(m, n) bind(C, name="rm_optimsmall_lm_work_len") result(r)
      import :: c_size_t
      integer(c_size_t), value :: m, n
      integer(c_size_t) :: r
    end function
    function rm_lm_robust_work_len(m, n) bind(C, name="rm_optimsmall_lm_robust_work_len") result(r)
      import :: c_size_t
      integer(c_size_t), value :: m, n
      integer(c_size_t) :: r
    end function
    function rm_bfgs(f, ctx, x, x_len, options, work, work_len, out, detail) &
        bind(C, name="rm_optimsmall_bfgs") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_double, c_size_t, rm_options, rm_minimum, rm_error_detail
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len
      type(rm_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_minimum), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_bfgs_fd(f, ctx, x, x_len, options, work, work_len, out, detail) &
        bind(C, name="rm_optimsmall_bfgs_fd") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_double, c_size_t, rm_options, rm_minimum, rm_error_detail
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len
      type(rm_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_minimum), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_lbfgs(f, ctx, x, x_len, history, options, work, work_len, out, detail) &
        bind(C, name="rm_optimsmall_lbfgs") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_double, c_size_t, rm_options, rm_minimum, rm_error_detail
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_double), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len, history
      type(rm_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_minimum), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_bfgs_f32(f, ctx, x, x_len, options, work, work_len, out, detail) &
        bind(C, name="rm_optimsmall_bfgs_f32") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_float, c_size_t, rm_options_f32, rm_minimum_f32, rm_error_detail
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len
      type(rm_options_f32), intent(in) :: options
      real(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_minimum_f32), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_bfgs_fd_f32(f, ctx, x, x_len, options, work, work_len, out, detail) &
        bind(C, name="rm_optimsmall_bfgs_fd_f32") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_float, c_size_t, rm_options_f32, rm_minimum_f32, rm_error_detail
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len
      type(rm_options_f32), intent(in) :: options
      real(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_minimum_f32), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_lbfgs_f32(f, ctx, x, x_len, history, options, work, work_len, out, detail) &
        bind(C, name="rm_optimsmall_lbfgs_f32") result(r)
      import :: c_int32_t, c_funptr, c_ptr, c_float, c_size_t, rm_options_f32, rm_minimum_f32, rm_error_detail
      type(c_funptr), value :: f
      type(c_ptr), value :: ctx
      real(c_float), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len, history
      type(rm_options_f32), intent(in) :: options
      real(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_minimum_f32), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_bfgs_work_len(n) bind(C, name="rm_optimsmall_bfgs_work_len") result(r)
      import :: c_size_t
      integer(c_size_t), value :: n
      integer(c_size_t) :: r
    end function
    function rm_bfgs_fd_work_len(n) bind(C, name="rm_optimsmall_bfgs_fd_work_len") result(r)
      import :: c_size_t
      integer(c_size_t), value :: n
      integer(c_size_t) :: r
    end function
    function rm_lbfgs_work_len(n, history) bind(C, name="rm_optimsmall_lbfgs_work_len") result(r)
      import :: c_size_t
      integer(c_size_t), value :: n, history
      integer(c_size_t) :: r
    end function

    !> Calibration curves. The curve is 0 (four parameter logistic), 1 (five parameter logistic)
    !> or 2 (Michaelis-Menten). Each function has an `_f32` form below.
    function rm_curve_work_len(curve, m) bind(C, name="rm_optimsmall_curve_work_len") result(r)
      import :: c_int32_t, c_size_t
      integer(c_int32_t), value :: curve
      integer(c_size_t), value :: m
      integer(c_size_t) :: r
    end function
    function rm_curve_value(curve, p, p_len, x, out, detail) bind(C, name="rm_optimsmall_curve_value") result(r)
      import :: c_int32_t, c_double, c_size_t, rm_error_detail
      integer(c_int32_t), value :: curve
      real(c_double), intent(in) :: p(*)
      integer(c_size_t), value :: p_len
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_curve_gradient(curve, p, p_len, x, grad, grad_len, out, detail) &
        bind(C, name="rm_optimsmall_curve_gradient") result(r)
      import :: c_int32_t, c_double, c_size_t, rm_error_detail
      integer(c_int32_t), value :: curve
      real(c_double), intent(in) :: p(*)
      integer(c_size_t), value :: p_len
      real(c_double), value :: x
      real(c_double), intent(inout) :: grad(*)
      integer(c_size_t), value :: grad_len
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_curve_start(curve, x, x_len, y, y_len, p, p_len, detail) &
        bind(C, name="rm_optimsmall_curve_start") result(r)
      import :: c_int32_t, c_double, c_size_t, rm_error_detail
      integer(c_int32_t), value :: curve
      real(c_double), intent(in) :: x(*), y(*)
      integer(c_size_t), value :: x_len, y_len
      real(c_double), intent(inout) :: p(*)
      integer(c_size_t), value :: p_len
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_curve_fit(curve, x, x_len, y, y_len, weights, weights_len, p, p_len, options, work, work_len, &
        out, detail) bind(C, name="rm_optimsmall_curve_fit") result(r)
      import :: c_int32_t, c_double, c_size_t, rm_error_detail, rm_options, rm_minimum
      integer(c_int32_t), value :: curve
      real(c_double), intent(in) :: x(*), y(*), weights(*)
      integer(c_size_t), value :: x_len, y_len, weights_len
      real(c_double), intent(inout) :: p(*)
      integer(c_size_t), value :: p_len
      type(rm_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_minimum), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_curve_covariance(curve, x, x_len, weights, weights_len, p, p_len, cost, cov, cov_len, &
        work, work_len, detail) bind(C, name="rm_optimsmall_curve_covariance") result(r)
      import :: c_int32_t, c_double, c_size_t, rm_error_detail
      integer(c_int32_t), value :: curve
      real(c_double), intent(in) :: x(*), weights(*), p(*)
      integer(c_size_t), value :: x_len, weights_len, p_len
      real(c_double), value :: cost
      real(c_double), intent(inout) :: cov(*), work(*)
      integer(c_size_t), value :: cov_len, work_len
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_curve_value_u(curve, p, p_len, cov, cov_len, x, out, out_sigma, detail) &
        bind(C, name="rm_optimsmall_curve_value_u") result(r)
      import :: c_int32_t, c_double, c_size_t, rm_error_detail
      integer(c_int32_t), value :: curve
      real(c_double), intent(in) :: p(*), cov(*)
      integer(c_size_t), value :: p_len, cov_len
      real(c_double), value :: x
      real(c_double), intent(out) :: out, out_sigma
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_curve_inverse(curve, p, p_len, y, out, detail) bind(C, name="rm_optimsmall_curve_inverse") result(r)
      import :: c_int32_t, c_double, c_size_t, rm_error_detail
      integer(c_int32_t), value :: curve
      real(c_double), intent(in) :: p(*)
      integer(c_size_t), value :: p_len
      real(c_double), value :: y
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_curve_inverse_u(curve, p, p_len, cov, cov_len, y, sigma_y, out, out_sigma, detail) &
        bind(C, name="rm_optimsmall_curve_inverse_u") result(r)
      import :: c_int32_t, c_double, c_size_t, rm_error_detail
      integer(c_int32_t), value :: curve
      real(c_double), intent(in) :: p(*), cov(*)
      integer(c_size_t), value :: p_len, cov_len
      real(c_double), value :: y, sigma_y
      real(c_double), intent(out) :: out, out_sigma
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_curve_half_response(curve, p, p_len, out, detail) &
        bind(C, name="rm_optimsmall_curve_half_response") result(r)
      import :: c_int32_t, c_double, c_size_t, rm_error_detail
      integer(c_int32_t), value :: curve
      real(c_double), intent(in) :: p(*)
      integer(c_size_t), value :: p_len
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_curve_half_response_u(curve, p, p_len, cov, cov_len, out, out_sigma, detail) &
        bind(C, name="rm_optimsmall_curve_half_response_u") result(r)
      import :: c_int32_t, c_double, c_size_t, rm_error_detail
      integer(c_int32_t), value :: curve
      real(c_double), intent(in) :: p(*), cov(*)
      integer(c_size_t), value :: p_len, cov_len
      real(c_double), intent(out) :: out, out_sigma
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function

    function rm_curve_value_f32(curve, p, p_len, x, out, detail) bind(C, name="rm_optimsmall_curve_value_f32") result(r)
      import :: c_int32_t, c_float, c_size_t, rm_error_detail
      integer(c_int32_t), value :: curve
      real(c_float), intent(in) :: p(*)
      integer(c_size_t), value :: p_len
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_curve_gradient_f32(curve, p, p_len, x, grad, grad_len, out, detail) &
        bind(C, name="rm_optimsmall_curve_gradient_f32") result(r)
      import :: c_int32_t, c_float, c_size_t, rm_error_detail
      integer(c_int32_t), value :: curve
      real(c_float), intent(in) :: p(*)
      integer(c_size_t), value :: p_len
      real(c_float), value :: x
      real(c_float), intent(inout) :: grad(*)
      integer(c_size_t), value :: grad_len
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_curve_start_f32(curve, x, x_len, y, y_len, p, p_len, detail) &
        bind(C, name="rm_optimsmall_curve_start_f32") result(r)
      import :: c_int32_t, c_float, c_size_t, rm_error_detail
      integer(c_int32_t), value :: curve
      real(c_float), intent(in) :: x(*), y(*)
      integer(c_size_t), value :: x_len, y_len
      real(c_float), intent(inout) :: p(*)
      integer(c_size_t), value :: p_len
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_curve_fit_f32(curve, x, x_len, y, y_len, weights, weights_len, p, p_len, options, work, work_len, &
        out, detail) bind(C, name="rm_optimsmall_curve_fit_f32") result(r)
      import :: c_int32_t, c_float, c_size_t, rm_error_detail, rm_options_f32, rm_minimum_f32
      integer(c_int32_t), value :: curve
      real(c_float), intent(in) :: x(*), y(*), weights(*)
      integer(c_size_t), value :: x_len, y_len, weights_len
      real(c_float), intent(inout) :: p(*)
      integer(c_size_t), value :: p_len
      type(rm_options_f32), intent(in) :: options
      real(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_minimum_f32), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_curve_covariance_f32(curve, x, x_len, weights, weights_len, p, p_len, cost, cov, cov_len, &
        work, work_len, detail) bind(C, name="rm_optimsmall_curve_covariance_f32") result(r)
      import :: c_int32_t, c_float, c_size_t, rm_error_detail
      integer(c_int32_t), value :: curve
      real(c_float), intent(in) :: x(*), weights(*), p(*)
      integer(c_size_t), value :: x_len, weights_len, p_len
      real(c_float), value :: cost
      real(c_float), intent(inout) :: cov(*), work(*)
      integer(c_size_t), value :: cov_len, work_len
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_curve_value_u_f32(curve, p, p_len, cov, cov_len, x, out, out_sigma, detail) &
        bind(C, name="rm_optimsmall_curve_value_u_f32") result(r)
      import :: c_int32_t, c_float, c_size_t, rm_error_detail
      integer(c_int32_t), value :: curve
      real(c_float), intent(in) :: p(*), cov(*)
      integer(c_size_t), value :: p_len, cov_len
      real(c_float), value :: x
      real(c_float), intent(out) :: out, out_sigma
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_curve_inverse_f32(curve, p, p_len, y, out, detail) &
        bind(C, name="rm_optimsmall_curve_inverse_f32") result(r)
      import :: c_int32_t, c_float, c_size_t, rm_error_detail
      integer(c_int32_t), value :: curve
      real(c_float), intent(in) :: p(*)
      integer(c_size_t), value :: p_len
      real(c_float), value :: y
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_curve_inverse_u_f32(curve, p, p_len, cov, cov_len, y, sigma_y, out, out_sigma, detail) &
        bind(C, name="rm_optimsmall_curve_inverse_u_f32") result(r)
      import :: c_int32_t, c_float, c_size_t, rm_error_detail
      integer(c_int32_t), value :: curve
      real(c_float), intent(in) :: p(*), cov(*)
      integer(c_size_t), value :: p_len, cov_len
      real(c_float), value :: y, sigma_y
      real(c_float), intent(out) :: out, out_sigma
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_curve_half_response_f32(curve, p, p_len, out, detail) &
        bind(C, name="rm_optimsmall_curve_half_response_f32") result(r)
      import :: c_int32_t, c_float, c_size_t, rm_error_detail
      integer(c_int32_t), value :: curve
      real(c_float), intent(in) :: p(*)
      integer(c_size_t), value :: p_len
      real(c_float), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_curve_half_response_u_f32(curve, p, p_len, cov, cov_len, out, out_sigma, detail) &
        bind(C, name="rm_optimsmall_curve_half_response_u_f32") result(r)
      import :: c_int32_t, c_float, c_size_t, rm_error_detail
      integer(c_int32_t), value :: curve
      real(c_float), intent(in) :: p(*), cov(*)
      integer(c_size_t), value :: p_len, cov_len
      real(c_float), intent(out) :: out, out_sigma
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_nnls_work_len(m, n) bind(C, name="rm_optimsmall_nnls_work_len") result(r)
      import :: c_size_t
      integer(c_size_t), value :: m, n
      integer(c_size_t) :: r
    end function
    function rm_nnls(a, a_len, m, n, b, b_len, x, x_len, work, work_len, out_residual_norm, out_iterations, &
        out_free_count, detail) bind(C, name="rm_optimsmall_nnls") result(r)
      import :: c_int32_t, c_double, c_size_t, rm_error_detail
      real(c_double), intent(in) :: a(*), b(*)
      integer(c_size_t), value :: a_len, m, n, b_len, x_len, work_len
      real(c_double), intent(inout) :: x(*), work(*)
      real(c_double), intent(out) :: out_residual_norm
      integer(c_int32_t), intent(out) :: out_iterations
      integer(c_size_t), intent(out) :: out_free_count
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_nnls_weighted(a, a_len, m, n, b, b_len, sigma, sigma_len, x, x_len, work, work_len, &
        out_residual_norm, out_iterations, out_free_count, detail) bind(C, name="rm_optimsmall_nnls_weighted") result(r)
      import :: c_int32_t, c_double, c_size_t, rm_error_detail
      real(c_double), intent(in) :: a(*), b(*), sigma(*)
      integer(c_size_t), value :: a_len, m, n, b_len, sigma_len, x_len, work_len
      real(c_double), intent(inout) :: x(*), work(*)
      real(c_double), intent(out) :: out_residual_norm
      integer(c_int32_t), intent(out) :: out_iterations
      integer(c_size_t), intent(out) :: out_free_count
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_bounded_least_squares(a, a_len, m, n, b, b_len, lower, lower_len, upper, upper_len, x, x_len, &
        work, work_len, out_residual_norm, out_iterations, out_free_count, detail) &
        bind(C, name="rm_optimsmall_bounded_least_squares") result(r)
      import :: c_int32_t, c_double, c_size_t, rm_error_detail
      real(c_double), intent(in) :: a(*), b(*), lower(*), upper(*)
      integer(c_size_t), value :: a_len, m, n, b_len, lower_len, upper_len, x_len, work_len
      real(c_double), intent(inout) :: x(*), work(*)
      real(c_double), intent(out) :: out_residual_norm
      integer(c_int32_t), intent(out) :: out_iterations
      integer(c_size_t), intent(out) :: out_free_count
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_nnls_covariance(a, a_len, m, n, x, x_len, residual_norm, cov, cov_len, work, work_len, detail) &
        bind(C, name="rm_optimsmall_nnls_covariance") result(r)
      import :: c_int32_t, c_double, c_size_t, rm_error_detail
      real(c_double), intent(in) :: a(*), x(*)
      integer(c_size_t), value :: a_len, m, n, x_len, cov_len, work_len
      real(c_double), value :: residual_norm
      real(c_double), intent(inout) :: cov(*), work(*)
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_nnls_with_sum_constraint(a, a_len, m, n, b, b_len, total, x, x_len, work, work_len, &
        out_residual_norm, out_iterations, out_free_count, detail) &
        bind(C, name="rm_optimsmall_nnls_with_sum_constraint") result(r)
      import :: c_int32_t, c_double, c_size_t, rm_error_detail
      real(c_double), intent(in) :: a(*), b(*)
      integer(c_size_t), value :: a_len, m, n, b_len, x_len, work_len
      real(c_double), value :: total
      real(c_double), intent(inout) :: x(*), work(*)
      real(c_double), intent(out) :: out_residual_norm
      integer(c_int32_t), intent(out) :: out_iterations
      integer(c_size_t), intent(out) :: out_free_count
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_odr_fit(model, deriv, ctx, n, m, q, x, x_len, y, y_len, sigma_x, sigma_x_len, sigma_y, sigma_y_len, &
        beta, beta_len, delta, delta_len, cov, cov_len, options, work, work_len, out, detail) &
        bind(C, name="rm_optimsmall_odr_fit") result(r)
      import :: c_funptr, c_int32_t, c_ptr, c_size_t, c_int64_t, c_int8_t, c_double, rm_options, rm_odr, rm_error_detail
      type(c_funptr), value :: model, deriv
      type(c_ptr), value :: ctx
      integer(c_size_t), value :: n, m, q
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), intent(in) :: y(*)
      integer(c_size_t), value :: y_len
      real(c_double), intent(in) :: sigma_x(*)
      integer(c_size_t), value :: sigma_x_len
      real(c_double), intent(in) :: sigma_y(*)
      integer(c_size_t), value :: sigma_y_len
      real(c_double), intent(inout) :: beta(*)
      integer(c_size_t), value :: beta_len
      real(c_double), intent(inout) :: delta(*)
      integer(c_size_t), value :: delta_len
      real(c_double), intent(inout) :: cov(*)
      integer(c_size_t), value :: cov_len
      type(rm_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_odr), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_odr_fit_implicit(model, deriv, ctx, n, m, q, x, x_len, y, y_len, sigma_x, sigma_x_len, sigma_y, sigma_y_len, &
        beta, beta_len, delta, delta_len, cov, cov_len, options, work, work_len, out, detail) &
        bind(C, name="rm_optimsmall_odr_fit_implicit") result(r)
      import :: c_funptr, c_int32_t, c_ptr, c_size_t, c_int64_t, c_int8_t, c_double, rm_options, rm_odr, rm_error_detail
      type(c_funptr), value :: model, deriv
      type(c_ptr), value :: ctx
      integer(c_size_t), value :: n, m, q
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), intent(in) :: y(*)
      integer(c_size_t), value :: y_len
      real(c_double), intent(in) :: sigma_x(*)
      integer(c_size_t), value :: sigma_x_len
      real(c_double), intent(in) :: sigma_y(*)
      integer(c_size_t), value :: sigma_y_len
      real(c_double), intent(inout) :: beta(*)
      integer(c_size_t), value :: beta_len
      real(c_double), intent(inout) :: delta(*)
      integer(c_size_t), value :: delta_len
      real(c_double), intent(inout) :: cov(*)
      integer(c_size_t), value :: cov_len
      type(rm_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_odr), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_odr_fit_fd(model, ctx, n, m, q, x, x_len, y, y_len, sigma_x, sigma_x_len, sigma_y, sigma_y_len, &
        beta, beta_len, delta, delta_len, cov, cov_len, options, work, work_len, out, detail) &
        bind(C, name="rm_optimsmall_odr_fit_fd") result(r)
      import :: c_funptr, c_int32_t, c_ptr, c_size_t, c_int64_t, c_int8_t, c_double, rm_options, rm_odr, rm_error_detail
      type(c_funptr), value :: model
      type(c_ptr), value :: ctx
      integer(c_size_t), value :: n, m, q
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), intent(in) :: y(*)
      integer(c_size_t), value :: y_len
      real(c_double), intent(in) :: sigma_x(*)
      integer(c_size_t), value :: sigma_x_len
      real(c_double), intent(in) :: sigma_y(*)
      integer(c_size_t), value :: sigma_y_len
      real(c_double), intent(inout) :: beta(*)
      integer(c_size_t), value :: beta_len
      real(c_double), intent(inout) :: delta(*)
      integer(c_size_t), value :: delta_len
      real(c_double), intent(inout) :: cov(*)
      integer(c_size_t), value :: cov_len
      type(rm_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_odr), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_odr_fit_cov(model, deriv, ctx, n, m, q, x, x_len, y, y_len, err_cov, err_cov_len, &
        beta, beta_len, delta, delta_len, cov, cov_len, options, work, work_len, out, detail) &
        bind(C, name="rm_optimsmall_odr_fit_cov") result(r)
      import :: c_funptr, c_int32_t, c_ptr, c_size_t, c_int64_t, c_int8_t, c_double, rm_options, rm_odr, rm_error_detail
      type(c_funptr), value :: model, deriv
      type(c_ptr), value :: ctx
      integer(c_size_t), value :: n, m, q
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), intent(in) :: y(*)
      integer(c_size_t), value :: y_len
      real(c_double), intent(in) :: err_cov(*)
      integer(c_size_t), value :: err_cov_len
      real(c_double), intent(inout) :: beta(*)
      integer(c_size_t), value :: beta_len
      real(c_double), intent(inout) :: delta(*)
      integer(c_size_t), value :: delta_len
      real(c_double), intent(inout) :: cov(*)
      integer(c_size_t), value :: cov_len
      type(rm_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_odr), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_odr_fixed(model, deriv, ctx, n, m, q, x, x_len, y, y_len, sigma_x, sigma_x_len, sigma_y, sigma_y_len, &
        fixed, fixed_len, lower, lower_len, upper, upper_len, &
        beta, beta_len, delta, delta_len, cov, cov_len, options, work, work_len, out, detail) &
        bind(C, name="rm_optimsmall_odr_fixed") result(r)
      import :: c_funptr, c_int32_t, c_ptr, c_size_t, c_int64_t, c_int8_t, c_double, rm_options, rm_odr, rm_error_detail
      type(c_funptr), value :: model, deriv
      type(c_ptr), value :: ctx
      integer(c_size_t), value :: n, m, q
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), intent(in) :: y(*)
      integer(c_size_t), value :: y_len
      real(c_double), intent(in) :: sigma_x(*)
      integer(c_size_t), value :: sigma_x_len
      real(c_double), intent(in) :: sigma_y(*)
      integer(c_size_t), value :: sigma_y_len
      integer(c_int8_t), intent(in) :: fixed(*)
      integer(c_size_t), value :: fixed_len
      real(c_double), intent(in) :: lower(*)
      integer(c_size_t), value :: lower_len
      real(c_double), intent(in) :: upper(*)
      integer(c_size_t), value :: upper_len
      real(c_double), intent(inout) :: beta(*)
      integer(c_size_t), value :: beta_len
      real(c_double), intent(inout) :: delta(*)
      integer(c_size_t), value :: delta_len
      real(c_double), intent(inout) :: cov(*)
      integer(c_size_t), value :: cov_len
      type(rm_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_odr), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_odr_fit_model(model, n, x, x_len, y, y_len, sigma_x, sigma_x_len, sigma_y, sigma_y_len, &
        beta, beta_len, delta, delta_len, cov, cov_len, options, work, work_len, out, detail) &
        bind(C, name="rm_optimsmall_odr_fit_model") result(r)
      import :: c_int32_t, c_ptr, c_size_t, c_int64_t, c_int8_t, c_double, rm_options, rm_odr, rm_error_detail
      integer(c_int32_t), value :: model
      integer(c_size_t), value :: n
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), intent(in) :: y(*)
      integer(c_size_t), value :: y_len
      real(c_double), intent(in) :: sigma_x(*)
      integer(c_size_t), value :: sigma_x_len
      real(c_double), intent(in) :: sigma_y(*)
      integer(c_size_t), value :: sigma_y_len
      real(c_double), intent(inout) :: beta(*)
      integer(c_size_t), value :: beta_len
      real(c_double), intent(inout) :: delta(*)
      integer(c_size_t), value :: delta_len
      real(c_double), intent(inout) :: cov(*)
      integer(c_size_t), value :: cov_len
      type(rm_options), intent(in) :: options
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_odr), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_odr_fit_f32(model, deriv, ctx, n, m, q, x, x_len, y, y_len, sigma_x, sigma_x_len, sigma_y, sigma_y_len, &
        beta, beta_len, delta, delta_len, cov, cov_len, options, work, work_len, out, detail) &
        bind(C, name="rm_optimsmall_odr_fit_f32") result(r)
      import :: c_funptr, c_int32_t, c_ptr, c_size_t, c_int64_t, c_int8_t, c_float, rm_options_f32, rm_odr_f32, rm_error_detail
      type(c_funptr), value :: model, deriv
      type(c_ptr), value :: ctx
      integer(c_size_t), value :: n, m, q
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), intent(in) :: y(*)
      integer(c_size_t), value :: y_len
      real(c_float), intent(in) :: sigma_x(*)
      integer(c_size_t), value :: sigma_x_len
      real(c_float), intent(in) :: sigma_y(*)
      integer(c_size_t), value :: sigma_y_len
      real(c_float), intent(inout) :: beta(*)
      integer(c_size_t), value :: beta_len
      real(c_float), intent(inout) :: delta(*)
      integer(c_size_t), value :: delta_len
      real(c_float), intent(inout) :: cov(*)
      integer(c_size_t), value :: cov_len
      type(rm_options_f32), intent(in) :: options
      real(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_odr_f32), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_odr_fit_implicit_f32(model, deriv, ctx, n, m, q, x, x_len, y, y_len, sigma_x, sigma_x_len, sigma_y, sigma_y_len, &
        beta, beta_len, delta, delta_len, cov, cov_len, options, work, work_len, out, detail) &
        bind(C, name="rm_optimsmall_odr_fit_implicit_f32") result(r)
      import :: c_funptr, c_int32_t, c_ptr, c_size_t, c_int64_t, c_int8_t, c_float, rm_options_f32, rm_odr_f32, rm_error_detail
      type(c_funptr), value :: model, deriv
      type(c_ptr), value :: ctx
      integer(c_size_t), value :: n, m, q
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), intent(in) :: y(*)
      integer(c_size_t), value :: y_len
      real(c_float), intent(in) :: sigma_x(*)
      integer(c_size_t), value :: sigma_x_len
      real(c_float), intent(in) :: sigma_y(*)
      integer(c_size_t), value :: sigma_y_len
      real(c_float), intent(inout) :: beta(*)
      integer(c_size_t), value :: beta_len
      real(c_float), intent(inout) :: delta(*)
      integer(c_size_t), value :: delta_len
      real(c_float), intent(inout) :: cov(*)
      integer(c_size_t), value :: cov_len
      type(rm_options_f32), intent(in) :: options
      real(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_odr_f32), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_odr_fit_fd_f32(model, ctx, n, m, q, x, x_len, y, y_len, sigma_x, sigma_x_len, sigma_y, sigma_y_len, &
        beta, beta_len, delta, delta_len, cov, cov_len, options, work, work_len, out, detail) &
        bind(C, name="rm_optimsmall_odr_fit_fd_f32") result(r)
      import :: c_funptr, c_int32_t, c_ptr, c_size_t, c_int64_t, c_int8_t, c_float, rm_options_f32, rm_odr_f32, rm_error_detail
      type(c_funptr), value :: model
      type(c_ptr), value :: ctx
      integer(c_size_t), value :: n, m, q
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), intent(in) :: y(*)
      integer(c_size_t), value :: y_len
      real(c_float), intent(in) :: sigma_x(*)
      integer(c_size_t), value :: sigma_x_len
      real(c_float), intent(in) :: sigma_y(*)
      integer(c_size_t), value :: sigma_y_len
      real(c_float), intent(inout) :: beta(*)
      integer(c_size_t), value :: beta_len
      real(c_float), intent(inout) :: delta(*)
      integer(c_size_t), value :: delta_len
      real(c_float), intent(inout) :: cov(*)
      integer(c_size_t), value :: cov_len
      type(rm_options_f32), intent(in) :: options
      real(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_odr_f32), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_odr_fit_cov_f32(model, deriv, ctx, n, m, q, x, x_len, y, y_len, err_cov, err_cov_len, &
        beta, beta_len, delta, delta_len, cov, cov_len, options, work, work_len, out, detail) &
        bind(C, name="rm_optimsmall_odr_fit_cov_f32") result(r)
      import :: c_funptr, c_int32_t, c_ptr, c_size_t, c_int64_t, c_int8_t, c_float, rm_options_f32, rm_odr_f32, rm_error_detail
      type(c_funptr), value :: model, deriv
      type(c_ptr), value :: ctx
      integer(c_size_t), value :: n, m, q
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), intent(in) :: y(*)
      integer(c_size_t), value :: y_len
      real(c_float), intent(in) :: err_cov(*)
      integer(c_size_t), value :: err_cov_len
      real(c_float), intent(inout) :: beta(*)
      integer(c_size_t), value :: beta_len
      real(c_float), intent(inout) :: delta(*)
      integer(c_size_t), value :: delta_len
      real(c_float), intent(inout) :: cov(*)
      integer(c_size_t), value :: cov_len
      type(rm_options_f32), intent(in) :: options
      real(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_odr_f32), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_odr_fixed_f32(model, deriv, ctx, n, m, q, x, x_len, y, y_len, sigma_x, sigma_x_len, sigma_y, sigma_y_len, &
        fixed, fixed_len, lower, lower_len, upper, upper_len, &
        beta, beta_len, delta, delta_len, cov, cov_len, options, work, work_len, out, detail) &
        bind(C, name="rm_optimsmall_odr_fixed_f32") result(r)
      import :: c_funptr, c_int32_t, c_ptr, c_size_t, c_int64_t, c_int8_t, c_float, rm_options_f32, rm_odr_f32, rm_error_detail
      type(c_funptr), value :: model, deriv
      type(c_ptr), value :: ctx
      integer(c_size_t), value :: n, m, q
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), intent(in) :: y(*)
      integer(c_size_t), value :: y_len
      real(c_float), intent(in) :: sigma_x(*)
      integer(c_size_t), value :: sigma_x_len
      real(c_float), intent(in) :: sigma_y(*)
      integer(c_size_t), value :: sigma_y_len
      integer(c_int8_t), intent(in) :: fixed(*)
      integer(c_size_t), value :: fixed_len
      real(c_float), intent(in) :: lower(*)
      integer(c_size_t), value :: lower_len
      real(c_float), intent(in) :: upper(*)
      integer(c_size_t), value :: upper_len
      real(c_float), intent(inout) :: beta(*)
      integer(c_size_t), value :: beta_len
      real(c_float), intent(inout) :: delta(*)
      integer(c_size_t), value :: delta_len
      real(c_float), intent(inout) :: cov(*)
      integer(c_size_t), value :: cov_len
      type(rm_options_f32), intent(in) :: options
      real(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_odr_f32), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_odr_fit_model_f32(model, n, x, x_len, y, y_len, sigma_x, sigma_x_len, sigma_y, sigma_y_len, &
        beta, beta_len, delta, delta_len, cov, cov_len, options, work, work_len, out, detail) &
        bind(C, name="rm_optimsmall_odr_fit_model_f32") result(r)
      import :: c_int32_t, c_ptr, c_size_t, c_int64_t, c_int8_t, c_float, rm_options_f32, rm_odr_f32, rm_error_detail
      integer(c_int32_t), value :: model
      integer(c_size_t), value :: n
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), intent(in) :: y(*)
      integer(c_size_t), value :: y_len
      real(c_float), intent(in) :: sigma_x(*)
      integer(c_size_t), value :: sigma_x_len
      real(c_float), intent(in) :: sigma_y(*)
      integer(c_size_t), value :: sigma_y_len
      real(c_float), intent(inout) :: beta(*)
      integer(c_size_t), value :: beta_len
      real(c_float), intent(inout) :: delta(*)
      integer(c_size_t), value :: delta_len
      real(c_float), intent(inout) :: cov(*)
      integer(c_size_t), value :: cov_len
      type(rm_options_f32), intent(in) :: options
      real(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_odr_f32), intent(inout) :: out
      type(rm_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: r
    end function
    function rm_odr_work_len(n, p, m, q) bind(C, name="rm_optimsmall_odr_work_len") result(r)
      import :: c_size_t
      integer(c_size_t), value :: n, p, m, q
      integer(c_size_t) :: r
    end function
  end interface

  public :: rm_curve_work_len, rm_curve_value, rm_curve_gradient, rm_curve_start, rm_curve_fit
  public :: rm_curve_covariance, rm_curve_value_u, rm_curve_inverse, rm_curve_inverse_u
  public :: rm_curve_half_response, rm_curve_half_response_u
  public :: rm_curve_value_f32, rm_curve_gradient_f32, rm_curve_start_f32, rm_curve_fit_f32
  public :: rm_curve_covariance_f32, rm_curve_value_u_f32, rm_curve_inverse_f32, rm_curve_inverse_u_f32
  public :: rm_curve_half_response_f32, rm_curve_half_response_u_f32
  public :: rm_optimsmall_error_kind, rm_options_default, rm_golden, rm_brent_min, rm_bracket_min
  public :: rm_cholesky_factor, rm_cholesky_solve, rm_cholesky_logdet, rm_cholesky_inverse, rm_cholesky_rank1_update
  public :: rm_covariance, rm_covariance_unscaled, rm_standard_errors, rm_correlation
  public :: rm_gradient_fd, rm_gradient_richardson, rm_derivative_richardson, rm_hessian_fd, rm_jacobian_fd
  public :: rm_nelder_mead, rm_powell, rm_nelder_mead_bounded, rm_powell_bounded
  public :: rm_levenberg_marquardt, rm_levenberg_marquardt_fd, rm_levenberg_marquardt_weighted
  public :: rm_levenberg_marquardt_robust
  public :: rm_nelder_mead_work_len, rm_powell_work_len, rm_lm_work_len, rm_lm_robust_work_len
  public :: rm_bfgs, rm_bfgs_fd, rm_lbfgs, rm_bfgs_f32, rm_bfgs_fd_f32, rm_lbfgs_f32
  public :: rm_bfgs_work_len, rm_bfgs_fd_work_len, rm_lbfgs_work_len
  public :: rm_options_default_f32, rm_golden_f32, rm_brent_min_f32, rm_bracket_min_f32
  public :: rm_cholesky_factor_f32, rm_cholesky_solve_f32, rm_cholesky_logdet_f32, rm_cholesky_inverse_f32
  public :: rm_cholesky_rank1_update_f32, rm_covariance_f32, rm_covariance_unscaled_f32, rm_standard_errors_f32
  public :: rm_correlation_f32, rm_gradient_fd_f32, rm_gradient_richardson_f32, rm_derivative_richardson_f32
  public :: rm_hessian_fd_f32, rm_jacobian_fd_f32, rm_nelder_mead_f32, rm_powell_f32
  public :: rm_nelder_mead_bounded_f32, rm_powell_bounded_f32, rm_levenberg_marquardt_f32, rm_levenberg_marquardt_fd_f32
  public :: rm_levenberg_marquardt_weighted_f32, rm_levenberg_marquardt_robust_f32
  public :: rm_nnls_work_len, rm_nnls, rm_nnls_weighted, rm_bounded_least_squares, rm_nnls_covariance
  public :: rm_nnls_with_sum_constraint
  public :: rm_error_kind_name, rm_version

  public :: rm_odr_fit, rm_odr_fit_implicit, rm_odr_fit_fd, rm_odr_fit_cov, rm_odr_fixed, rm_odr_fit_model
  public :: rm_odr_fit_f32, rm_odr_fit_implicit_f32, rm_odr_fit_fd_f32, rm_odr_fit_cov_f32
  public :: rm_odr_fixed_f32, rm_odr_fit_model_f32, rm_odr_work_len

contains

  !> Copy a NUL-terminated C string to a Fortran string.
  function c_to_f(p) result(s)
    type(c_ptr), intent(in) :: p
    character(len=:), allocatable :: s
    character(kind=c_char), pointer :: chars(:)
    integer :: n
    if (.not. c_associated(p)) then
      s = ''
      return
    end if
    call c_f_pointer(p, chars, [4096])
    n = 0
    do while (n < 4096)
      if (chars(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: s)
    s = transfer(chars(1:n), s)
  end function c_to_f

  !> Name of the error kind of a status code.
  function rm_error_kind_name(code) result(s)
    integer(c_int32_t), intent(in) :: code
    character(len=:), allocatable :: s
    s = c_to_f(c_error_kind_name(code))
  end function rm_error_kind_name

  !> Version text of the C library.
  function rm_version() result(s)
    character(len=:), allocatable :: s
    s = c_to_f(c_version())
  end function rm_version

end module ricemath_optimsmall
