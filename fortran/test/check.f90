!> Tests of the Fortran binding. Replays rows of tests/fixtures/cases.tsv (made by tools/oracle)
!> for the problems parabola, sphere3, booth and nan_fn, then calls the other functions of the
!> header and checks the error paths. Run from the fortran/ directory (or set RM_FIXTURES).
program check
  use, intrinsic :: iso_c_binding
  use ricemath_optimsmall
  use check_callbacks
  implicit none

  integer :: failures = 0, replayed = 0
  character(len=512) :: path
  integer :: stat

  call get_environment_variable('RM_FIXTURES', path, status=stat)
  if (stat /= 0) path = '../tests/fixtures/cases.tsv'

  call replay(trim(path))
  call test_misc()
  call test_errors()
  call test_fit()
  call test_single()
  call test_bfgs()

  print '(a,i0,a,i0,a)', 'fortran: ', replayed, ' fixture rows replayed, ', failures, ' failures'
  if (replayed < 70) then
    print '(a)', 'too few fixture rows replayed'
    failures = failures + 1
  end if
  if (failures /= 0) error stop 1

contains

  ! ---- helpers ---------------------------------------------------------------------------
  subroutine expect(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', 'FAIL: ', what
    end if
  end subroutine expect

  subroutine split(line, fields, nf)
    character(len=*), intent(in) :: line
    character(len=64), intent(out) :: fields(24)
    integer, intent(out) :: nf
    integer :: i, start
    nf = 0
    fields = ''
    start = 1
    do i = 1, len_trim(line) + 1
      if (i > len_trim(line) .or. line(i:i) == achar(9)) then
        nf = nf + 1
        if (nf <= 24) fields(nf) = line(start:i - 1)
        start = i + 1
      end if
    end do
  end subroutine split

  function num(s) result(v)
    character(len=*), intent(in) :: s
    real(c_double) :: v
    integer :: ios
    read (s, *, iostat=ios) v
    if (ios /= 0) v = ieee_nan()
  end function num

  function status_of(name) result(code)
    character(len=*), intent(in) :: name
    integer(c_int32_t) :: code
    code = RM_INVALID_INPUT
    if (index(name, 'NonFiniteValue') == 1) code = RM_NON_FINITE_VALUE
    if (index(name, 'IterationLimit') == 1) code = RM_ITERATION_LIMIT
    if (index(name, 'NotPositiveDefinite') == 1) code = RM_NOT_POSITIVE_DEFINITE
  end function status_of

  subroutine make_options(fields, o)
    character(len=64), intent(in) :: fields(24)
    type(rm_options), intent(out) :: o
    type(rm_error_detail) :: d
    integer(c_int32_t) :: st
    st = rm_options_default(o, d)
    if (trim(fields(7)) /= '-') then
      o%xtol_abs = num(fields(7))
      o%xtol_rel = num(fields(7))
    end if
    if (trim(fields(8)) /= '-') then
      o%ftol_abs = num(fields(8))
      o%ftol_rel = num(fields(8))
    end if
    if (trim(fields(9)) /= '-') o%max_evals = int(num(fields(9)))
  end subroutine make_options

  function close_to(got, want, tol) result(ok)
    real(c_double), intent(in) :: got, want, tol
    logical :: ok
    ok = abs(got - want) <= tol * max(1.0_c_double, abs(want))
  end function close_to

  ! ---- fixture replay --------------------------------------------------------------------
  subroutine replay(file)
    character(len=*), intent(in) :: file
    character(len=2048) :: line
    character(len=64) :: f(24)
    integer :: u, ios, nf
    open (newunit=u, file=file, status='old', action='read', iostat=ios)
    if (ios /= 0) then
      print '(2a)', 'cannot open ', file
      failures = failures + 1
      return
    end if
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (len_trim(line) == 0 .or. line(1:1) == '#') cycle
      call split(line, f, nf)
      if (nf < 12) cycle
      select case (trim(f(1)))
      case ('golden', 'brent_min')
        if (trim(f(2)) == 'parabola' .or. trim(f(2)) == 'nan_fn') call row_scalar(f)
      case ('bracket_min')
        if (trim(f(2)) == 'parabola') call row_bracket(f)
      case ('nelder_mead', 'powell')
        if (trim(f(2)) == 'sphere3' .or. trim(f(2)) == 'booth' .or. trim(f(2)) == 'nan_fn') call row_nd(f)
      end select
    end do
    close (u)
  end subroutine replay

  subroutine row_scalar(f)
    character(len=64), intent(in) :: f(24)
    type(rm_options) :: o
    type(rm_scalar) :: out
    type(rm_error_detail) :: d
    integer(c_int32_t) :: st
    type(c_funptr) :: fp
    real(c_double) :: want
    call make_options(f, o)
    if (trim(f(2)) == 'nan_fn') then
      fp = c_funloc(nan_1d)
    else
      fp = c_funloc(parabola)
    end if
    out = rm_scalar(0, 0, 0, 0, 0, 0, 0)
    if (trim(f(1)) == 'golden') then
      st = rm_golden(fp, c_null_ptr, num(f(4)), num(f(5)), o, out, d)
    else
      st = rm_brent_min(fp, c_null_ptr, num(f(4)), num(f(5)), o, out, d)
    end if
    replayed = replayed + 1
    if (trim(f(12)) /= '-') then
      call expect(rm_optimsmall_error_kind(st) == status_of(f(12)), 'status of '//trim(f(1))//' '//trim(f(3)))
      return
    end if
    call expect(st == RM_OK, 'status ok '//trim(f(1)))
    want = num(f(13))
    if (trim(f(11)) == '0') then
      call expect(close_to(out%x, want, num(f(16))), trim(f(1))//' x')
    else
      call expect(close_to(out%value, want, 1.0e-6_c_double), trim(f(1))//' value')
    end if
  end subroutine row_scalar

  subroutine row_bracket(f)
    character(len=64), intent(in) :: f(24)
    type(rm_options) :: o
    type(rm_bracket) :: out
    type(rm_error_detail) :: d
    integer(c_int32_t) :: st
    real(c_double) :: got(6)
    call make_options(f, o)
    out = rm_bracket(0, 0, 0, 0, 0, 0, 0)
    st = rm_bracket_min(c_funloc(parabola), c_null_ptr, num(f(4)), num(f(5)), o, out, d)
    replayed = replayed + 1
    if (trim(f(12)) /= '-') then
      call expect(rm_optimsmall_error_kind(st) == status_of(f(12)), 'status of bracket_min '//trim(f(3)))
      return
    end if
    call expect(st == RM_OK, 'status ok bracket_min')
    got = [out%a, out%b, out%c, out%fa, out%fb, out%fc]
    call expect(close_to(got(int(num(f(11))) + 1), num(f(13)), 1.0e-9_c_double), 'bracket_min component')
  end subroutine row_bracket

  subroutine row_nd(f)
    character(len=64), intent(in) :: f(24)
    type(rm_options) :: o
    type(rm_minimum) :: out
    type(rm_error_detail) :: d
    integer(c_int32_t) :: st
    real(c_double) :: x(4), work(256), got
    type(c_funptr) :: fp
    integer(c_size_t) :: n
    integer :: k, idx
    call make_options(f, o)
    x = 0.0_c_double
    if (trim(f(2)) == 'sphere3') then
      n = 3
      fp = c_funloc(sphere3)
    else if (trim(f(2)) == 'booth') then
      n = 2
      fp = c_funloc(booth)
    else
      n = 2
      fp = c_funloc(nan_n)
    end if
    ! the start point is the zero vector in every row replayed here
    do k = 1, int(n)
      x(k) = 0.0_c_double
    end do
    out = rm_minimum(0, 0, 0, 0, 0)
    work = 0.0_c_double
    if (trim(f(1)) == 'nelder_mead') then
      st = rm_nelder_mead(fp, c_null_ptr, x, n, o, work, rm_nelder_mead_work_len(n), out, d)
    else
      st = rm_powell(fp, c_null_ptr, x, n, o, work, rm_powell_work_len(n), out, d)
    end if
    replayed = replayed + 1
    if (trim(f(12)) /= '-') then
      call expect(rm_optimsmall_error_kind(st) == status_of(f(12)), 'status of '//trim(f(1))//' '//trim(f(2)))
      return
    end if
    call expect(st == RM_OK, 'status ok '//trim(f(1))//' '//trim(f(2)))
    idx = int(num(f(11)))
    if (idx < int(n)) then
      got = x(idx + 1)
    else
      got = out%value
    end if
    call expect(close_to(got, num(f(13)), max(num(f(16)), 1.0e-6_c_double)), trim(f(1))//' '//trim(f(2))//' component')
  end subroutine row_nd

  ! ---- the other functions of the header (results of the C library as the reference) -----
  subroutine test_misc()
    type(rm_error_detail) :: d
    integer(c_int32_t) :: st, ev
    real(c_double) :: a(4), b(2), g(3), x3(3), x2(2), h(4), s, out, se(2), corr(4), cov(4), work(64), jac(6), r0(3), jw(8)
    type(rm_options) :: o
    type(rm_minimum) :: mn
    real(c_double) :: lo(2), hi(2), wk(256), xx(2)
    type(rm_error_detail) :: d2

    call expect(len(rm_version()) > 0, 'version text')
    call expect(rm_error_kind_name(RM_INVALID_INPUT) /= '', 'error kind name')
    call expect(rm_optimsmall_error_kind(RM_OK) >= 0, 'error kind')

    ! cholesky of [4 2; 2 3] (column-major, full storage), solve, logdet, inverse
    a = [4.0_c_double, 2.0_c_double, 2.0_c_double, 3.0_c_double]
    st = rm_cholesky_factor(a, 4_c_size_t, 2_c_size_t, d)
    call expect(st == RM_OK, 'cholesky_factor')
    call expect(close_to(a(1), 2.0_c_double, 1.0e-14_c_double), 'cholesky L11')
    b = [6.0_c_double, 5.0_c_double]
    st = rm_cholesky_solve(a, 4_c_size_t, 2_c_size_t, b, 2_c_size_t, d)
    call expect(st == RM_OK, 'cholesky_solve')
    call expect(close_to(4.0_c_double * b(1) + 2.0_c_double * b(2), 6.0_c_double, 1.0e-12_c_double), 'solve residual 1')
    call expect(close_to(2.0_c_double * b(1) + 3.0_c_double * b(2), 5.0_c_double, 1.0e-12_c_double), 'solve residual 2')
    st = rm_cholesky_logdet(a, 4_c_size_t, 2_c_size_t, s, d)
    call expect(st == RM_OK .and. close_to(s, log(8.0_c_double), 1.0e-12_c_double), 'cholesky_logdet')
    st = rm_cholesky_inverse(a, 4_c_size_t, 2_c_size_t, h, 4_c_size_t, d)
    call expect(st == RM_OK .and. close_to(h(1), 3.0_c_double / 8.0_c_double, 1.0e-12_c_double), 'cholesky_inverse')
    b = [1.0_c_double, 0.0_c_double]
    st = rm_cholesky_rank1_update(a, 4_c_size_t, 2_c_size_t, b, 2_c_size_t, d)
    call expect(st == RM_OK, 'cholesky_rank1_update')

    ! covariance of a 3 x 2 Jacobian (column or row order does not matter for the status)
    jac = [1.0_c_double, 0.0_c_double, 1.0_c_double, 0.0_c_double, 1.0_c_double, 1.0_c_double]
    st = rm_covariance_unscaled(jac, 6_c_size_t, 3_c_size_t, 2_c_size_t, cov, 4_c_size_t, work, 64_c_size_t, d)
    call expect(st == RM_OK, 'covariance_unscaled')
    st = rm_covariance(jac, 6_c_size_t, 3_c_size_t, 2_c_size_t, 0.5_c_double, cov, 4_c_size_t, work, 64_c_size_t, d)
    call expect(st == RM_OK, 'covariance')
    st = rm_standard_errors(cov, 4_c_size_t, 2_c_size_t, se, 2_c_size_t, d)
    call expect(st == RM_OK .and. se(1) > 0.0_c_double, 'standard_errors')
    st = rm_correlation(cov, 4_c_size_t, 2_c_size_t, corr, 4_c_size_t, d)
    call expect(st == RM_OK .and. close_to(corr(1), 1.0_c_double, 1.0e-12_c_double), 'correlation')

    ! derivatives of sphere3 at the origin: gradient (-2, 4, -1), diagonal Hessian 2
    x3 = 0.0_c_double
    st = rm_gradient_fd(c_funloc(sphere3), c_null_ptr, x3, 3_c_size_t, g, 3_c_size_t, ev, d)
    call expect(st == RM_OK .and. close_to(g(2), 4.0_c_double, 1.0e-5_c_double), 'gradient_fd')
    x3 = 0.0_c_double
    st = rm_gradient_richardson(c_funloc(sphere3), c_null_ptr, x3, 3_c_size_t, g, 3_c_size_t, ev, d)
    call expect(st == RM_OK .and. close_to(g(1), -2.0_c_double, 1.0e-8_c_double), 'gradient_richardson')
    st = rm_derivative_richardson(c_funloc(parabola), c_null_ptr, 5.0_c_double, out, ev, d)
    call expect(st == RM_OK .and. close_to(out, 6.0_c_double, 1.0e-8_c_double), 'derivative_richardson')
    x2 = 0.0_c_double
    st = rm_hessian_fd(c_funloc(booth), c_null_ptr, x2, 2_c_size_t, h, 4_c_size_t, ev, d)
    call expect(st == RM_OK .and. close_to(h(1), 10.0_c_double, 1.0e-3_c_double), 'hessian_fd')
    x2 = 0.0_c_double
    r0 = [-1.0_c_double, -3.0_c_double, -4.0_c_double]
    st = rm_jacobian_fd(c_funloc(line_resid), c_null_ptr, x2, 2_c_size_t, r0, 3_c_size_t, jac, 6_c_size_t, &
      jw, 8_c_size_t, ev, d)
    call expect(st == RM_OK, 'jacobian_fd')

    ! optimisers
    st = rm_options_default(o, d)
    xx = 0.0_c_double
    st = rm_levenberg_marquardt_fd(c_funloc(line_resid), c_null_ptr, xx, 2_c_size_t, 3_c_size_t, o, wk, &
      rm_lm_work_len(3_c_size_t, 2_c_size_t), mn, d)
    call expect(st == RM_OK .and. close_to(xx(1), 1.0_c_double, 1.0e-6_c_double), 'levenberg_marquardt_fd')
    lo = -10.0_c_double
    hi = 10.0_c_double
    xx = 0.0_c_double
    st = rm_nelder_mead_bounded(c_funloc(booth), c_null_ptr, xx, 2_c_size_t, lo, 2_c_size_t, hi, 2_c_size_t, o, wk, &
      rm_nelder_mead_work_len(2_c_size_t), mn, d)
    call expect(st == RM_OK .and. close_to(xx(1), 1.0_c_double, 1.0e-4_c_double), 'nelder_mead_bounded')
    xx = 0.0_c_double
    st = rm_powell_bounded(c_funloc(booth), c_null_ptr, xx, 2_c_size_t, lo, 2_c_size_t, hi, 2_c_size_t, o, wk, &
      rm_powell_work_len(2_c_size_t), mn, d)
    call expect(st == RM_OK .and. close_to(xx(2), 3.0_c_double, 1.0e-4_c_double), 'powell_bounded')
    call expect(rm_lm_robust_work_len(3_c_size_t, 2_c_size_t) > 0, 'lm_robust_work_len')
    d2%code = 0
  end subroutine test_misc

  ! ---- input the C library rejects: a status comes back and the process goes on ----------
  subroutine test_errors()
    type(rm_error_detail) :: d
    type(rm_options) :: o
    type(rm_scalar) :: out
    real(c_double) :: a(4), b(2)
    integer(c_int32_t) :: st
    st = rm_options_default(o, d)
    st = rm_golden(c_funloc(parabola), c_null_ptr, 5.0_c_double, 5.0_c_double, o, out, d)
    call expect(rm_optimsmall_error_kind(st) == RM_INVALID_INPUT, 'equal interval ends are rejected')
    call expect(rm_error_kind_name(st) /= '', 'error kind name of a rejection')
    a = [1.0_c_double, 2.0_c_double, 2.0_c_double, 1.0_c_double]
    st = rm_cholesky_factor(a, 4_c_size_t, 2_c_size_t, d)
    call expect(rm_optimsmall_error_kind(st) == RM_NOT_POSITIVE_DEFINITE, 'indefinite matrix is rejected')
    st = rm_cholesky_factor(a, 3_c_size_t, 2_c_size_t, d)
    call expect(rm_optimsmall_error_kind(st) == RM_INVALID_INPUT, 'wrong length is rejected')
    b = 0.0_c_double
    st = rm_cholesky_solve(a, 4_c_size_t, 2_c_size_t, b, 1_c_size_t, d)
    call expect(st /= RM_OK, 'short right side is rejected')
  end subroutine test_errors

  ! ---- curve fitting with a Jacobian: the data fit exactly at (1, 3) ----------------------
  subroutine test_fit()
    type(rm_error_detail) :: d
    type(rm_options) :: o
    type(rm_minimum) :: mn
    real(c_double) :: x(2), w(3), wk(256)
    integer(c_int32_t) :: st
    st = rm_options_default(o, d)
    x = 0.0_c_double
    st = rm_levenberg_marquardt(c_funloc(line_resid), c_funloc(line_jac), c_null_ptr, x, 2_c_size_t, 3_c_size_t, &
      o, wk, rm_lm_work_len(3_c_size_t, 2_c_size_t), mn, d)
    call expect(st == RM_OK .and. close_to(x(2), 3.0_c_double, 1.0e-6_c_double), 'levenberg_marquardt')
    x = 0.0_c_double
    w = 1.0_c_double
    st = rm_levenberg_marquardt_weighted(c_funloc(line_resid), c_funloc(line_jac), c_null_ptr, w, 3_c_size_t, &
      x, 2_c_size_t, 3_c_size_t, o, wk, rm_lm_work_len(3_c_size_t, 2_c_size_t), mn, d)
    call expect(st == RM_OK .and. close_to(x(2), 3.0_c_double, 1.0e-6_c_double), 'levenberg_marquardt_weighted')
    x = 0.0_c_double
    st = rm_levenberg_marquardt_robust(c_funloc(line_resid), c_funloc(line_jac), c_null_ptr, 1_c_int32_t, &
      1.0_c_double, x, 2_c_size_t, 3_c_size_t, o, wk, rm_lm_robust_work_len(3_c_size_t, 2_c_size_t), mn, d)
    call expect(st == RM_OK .and. close_to(x(2), 3.0_c_double, 1.0e-4_c_double), 'levenberg_marquardt_robust')
  end subroutine test_fit

  ! ---- single precision: each _f32 function against the same known answers ----------------
  subroutine test_single()
    type(rm_error_detail) :: d
    type(rm_options_f32) :: o
    type(rm_scalar_f32) :: sc
    type(rm_bracket_f32) :: br
    type(rm_minimum_f32) :: mn
    real(c_float) :: a(4), b(2), g(3), x3(3), x2(2), h(4), s, out, se(2), corr(4), cov(4), work(256), jac(6), r0(3)
    real(c_float) :: lo(2), hi(2), w(3), tol
    integer(c_int32_t) :: st, ev
    integer(c_size_t) :: n2, n3, n4, nw
    n2 = 2
    n3 = 3
    n4 = 4
    nw = 256
    tol = 1.0e-2_c_float
    st = rm_options_default_f32(o, d)
    call expect(st == RM_OK, 'options_default_f32')
    st = rm_golden_f32(c_funloc(parabola_f32), c_null_ptr, 0.0_c_float, 5.0_c_float, o, sc, d)
    call expect(st == RM_OK .and. near(sc%x, 2.0_c_float, tol), 'golden_f32')
    st = rm_brent_min_f32(c_funloc(parabola_f32), c_null_ptr, 0.0_c_float, 5.0_c_float, o, sc, d)
    call expect(st == RM_OK .and. near(sc%x, 2.0_c_float, tol), 'brent_min_f32')
    st = rm_golden_f32(c_funloc(nan_1d_f32), c_null_ptr, 0.0_c_float, 5.0_c_float, o, sc, d)
    call expect(rm_optimsmall_error_kind(st) == RM_NON_FINITE_VALUE, 'golden_f32 NaN is a status')
    st = rm_bracket_min_f32(c_funloc(parabola_f32), c_null_ptr, 0.0_c_float, 1.0_c_float, o, br, d)
    call expect(st == RM_OK .and. br%fb <= br%fa .and. br%fb <= br%fc, 'bracket_min_f32')

    a = [4.0_c_float, 2.0_c_float, 2.0_c_float, 3.0_c_float]
    st = rm_cholesky_factor_f32(a, n4, n2, d)
    call expect(st == RM_OK .and. near(a(1), 2.0_c_float, tol), 'cholesky_factor_f32')
    b = [6.0_c_float, 5.0_c_float]
    st = rm_cholesky_solve_f32(a, n4, n2, b, n2, d)
    call expect(st == RM_OK .and. near(b(1), 1.0_c_float, tol), 'cholesky_solve_f32')
    st = rm_cholesky_logdet_f32(a, n4, n2, s, d)
    call expect(st == RM_OK .and. near(s, log(8.0_c_float), tol), 'cholesky_logdet_f32')
    st = rm_cholesky_inverse_f32(a, n4, n2, h, n4, d)
    call expect(st == RM_OK .and. near(h(1), 0.375_c_float, tol), 'cholesky_inverse_f32')
    b = [1.0_c_float, 0.0_c_float]
    st = rm_cholesky_rank1_update_f32(a, n4, n2, b, n2, d)
    call expect(st == RM_OK .and. near(a(1), sqrt(5.0_c_float), tol), 'cholesky_rank1_update_f32')

    jac = [1.0_c_float, 0.0_c_float, 1.0_c_float, 0.0_c_float, 1.0_c_float, 1.0_c_float]
    st = rm_covariance_unscaled_f32(jac, 6_c_size_t, n3, n2, cov, n4, work, nw, d)
    call expect(st == RM_OK, 'covariance_unscaled_f32')
    st = rm_covariance_f32(jac, 6_c_size_t, n3, n2, 0.5_c_float, cov, n4, work, nw, d)
    call expect(st == RM_OK, 'covariance_f32')
    st = rm_standard_errors_f32(cov, n4, n2, se, n2, d)
    call expect(st == RM_OK .and. se(1) > 0.0_c_float, 'standard_errors_f32')
    st = rm_correlation_f32(cov, n4, n2, corr, n4, d)
    call expect(st == RM_OK .and. near(corr(1), 1.0_c_float, tol), 'correlation_f32')

    x3 = 0.0_c_float
    st = rm_gradient_fd_f32(c_funloc(sphere3_f32), c_null_ptr, x3, n3, g, n3, ev, d)
    call expect(st == RM_OK .and. near(g(2), 4.0_c_float, 0.1_c_float), 'gradient_fd_f32')
    x3 = 0.0_c_float
    st = rm_gradient_richardson_f32(c_funloc(sphere3_f32), c_null_ptr, x3, n3, g, n3, ev, d)
    call expect(st == RM_OK .and. near(g(1), -2.0_c_float, tol), 'gradient_richardson_f32')
    st = rm_derivative_richardson_f32(c_funloc(parabola_f32), c_null_ptr, 5.0_c_float, out, ev, d)
    call expect(st == RM_OK .and. near(out, 6.0_c_float, tol), 'derivative_richardson_f32')
    x2 = 0.0_c_float
    st = rm_hessian_fd_f32(c_funloc(booth_f32), c_null_ptr, x2, n2, h, n4, ev, d)
    call expect(st == RM_OK .and. near(h(1), 10.0_c_float, 0.5_c_float), 'hessian_fd_f32')
    x2 = 0.0_c_float
    r0 = [-1.0_c_float, -3.0_c_float, -4.0_c_float]
    st = rm_jacobian_fd_f32(c_funloc(line_resid_f32), c_null_ptr, x2, n2, r0, n3, jac, 6_c_size_t, work, nw, ev, d)
    call expect(st == RM_OK .and. near(jac(1), 1.0_c_float, tol), 'jacobian_fd_f32')

    x2 = 0.0_c_float
    st = rm_nelder_mead_f32(c_funloc(booth_f32), c_null_ptr, x2, n2, o, work, rm_nelder_mead_work_len(n2), mn, d)
    call expect(st == RM_OK .and. near(x2(1), 1.0_c_float, tol), 'nelder_mead_f32')
    x2 = 0.0_c_float
    st = rm_powell_f32(c_funloc(booth_f32), c_null_ptr, x2, n2, o, work, rm_powell_work_len(n2), mn, d)
    call expect(st == RM_OK .and. near(x2(2), 3.0_c_float, tol), 'powell_f32')
    lo = -10.0_c_float
    hi = 10.0_c_float
    x2 = 0.0_c_float
    st = rm_nelder_mead_bounded_f32(c_funloc(booth_f32), c_null_ptr, x2, n2, lo, n2, hi, n2, o, work, &
      rm_nelder_mead_work_len(n2), mn, d)
    call expect(st == RM_OK .and. near(x2(1), 1.0_c_float, tol), 'nelder_mead_bounded_f32')
    x2 = 0.0_c_float
    st = rm_powell_bounded_f32(c_funloc(booth_f32), c_null_ptr, x2, n2, lo, n2, hi, n2, o, work, &
      rm_powell_work_len(n2), mn, d)
    call expect(st == RM_OK .and. near(x2(2), 3.0_c_float, tol), 'powell_bounded_f32')
    x2 = 0.0_c_float
    st = rm_levenberg_marquardt_f32(c_funloc(line_resid_f32), c_funloc(line_jac_f32), c_null_ptr, x2, n2, n3, o, &
      work, rm_lm_work_len(n3, n2), mn, d)
    call expect(st == RM_OK .and. near(x2(2), 3.0_c_float, tol), 'levenberg_marquardt_f32')
    x2 = 0.0_c_float
    st = rm_levenberg_marquardt_fd_f32(c_funloc(line_resid_f32), c_null_ptr, x2, n2, n3, o, work, &
      rm_lm_work_len(n3, n2), mn, d)
    call expect(st == RM_OK .and. near(x2(2), 3.0_c_float, tol), 'levenberg_marquardt_fd_f32')
    x2 = 0.0_c_float
    w = 1.0_c_float
    st = rm_levenberg_marquardt_weighted_f32(c_funloc(line_resid_f32), c_funloc(line_jac_f32), c_null_ptr, w, n3, &
      x2, n2, n3, o, work, rm_lm_work_len(n3, n2), mn, d)
    call expect(st == RM_OK .and. near(x2(2), 3.0_c_float, tol), 'levenberg_marquardt_weighted_f32')
    x2 = 0.0_c_float
    st = rm_levenberg_marquardt_robust_f32(c_funloc(line_resid_f32), c_funloc(line_jac_f32), c_null_ptr, &
      1_c_int32_t, 1.0_c_float, x2, n2, n3, o, work, rm_lm_robust_work_len(n3, n2), mn, d)
    call expect(st == RM_OK .and. near(x2(2), 3.0_c_float, tol), 'levenberg_marquardt_robust_f32')
  end subroutine test_single

  ! ---- BFGS and L-BFGS: the quadratic rows of tests/data/bfgs.tsv and one invalid input ----
  subroutine test_bfgs()
    character(len=4096) :: line, path
    character(len=32) :: key
    integer :: u, ios, stat, n, t1, t2, t3, t4, rows
    type(rm_error_detail) :: d
    type(rm_options) :: o
    type(rm_minimum) :: mn
    real(c_double) :: x(32), want(32), wk(4096)
    integer(c_int32_t) :: st
    call get_environment_variable('RM_BFGS_DATA', path, status=stat)
    if (stat /= 0) path = '../tests/data/bfgs.tsv'
    open (newunit=u, file=trim(path), status='old', action='read', iostat=ios)
    if (ios /= 0) then
      print '(2a)', 'cannot open ', trim(path)
      failures = failures + 1
      return
    end if
    st = rm_options_default(o, d)
    ! as in tests/bfgs.rs: only the slope test stops the run
    o%xtol_abs = 0.0_c_double
    o%xtol_rel = 0.0_c_double
    o%ftol_abs = 0.0_c_double
    o%ftol_rel = 0.0_c_double
    o%gtol = 1.0e-11_c_double
    rows = 0
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (len_trim(line) == 0 .or. line(1:1) == '#') cycle
      t1 = index(line, achar(9))
      t2 = t1 + index(line(t1 + 1:), achar(9))
      t3 = t2 + index(line(t2 + 1:), achar(9))
      t4 = t3 + index(line(t3 + 1:), achar(9))
      if (line(1:t1 - 1) /= 'bfgs' .or. line(t1 + 1:t2 - 1) /= 'quadratic') cycle
      read (line(t2 + 1:t3 - 1), *) n
      read (line(t3 + 1:t4 - 1), *) want(1:n)
      rows = rows + 1
      write (key, '(a,i0)') 'quadratic n=', n
      x = 0.0_c_double
      st = rm_bfgs(c_funloc(quad_grad), c_null_ptr, x, int(n, c_size_t), o, wk, rm_bfgs_work_len(int(n, c_size_t)), mn, d)
      call expect(st == RM_OK .and. maxval(abs(x(1:n) - want(1:n))) < 1.0e-9_c_double, 'bfgs '//trim(key))
      x = 0.0_c_double
      st = rm_lbfgs(c_funloc(quad_grad), c_null_ptr, x, int(n, c_size_t), 40_c_size_t, o, wk, &
        rm_lbfgs_work_len(int(n, c_size_t), 40_c_size_t), mn, d)
      call expect(st == RM_OK .and. maxval(abs(x(1:n) - want(1:n))) < 1.0e-9_c_double, 'lbfgs '//trim(key))
      if (n == 5) then
        o%gtol = 1.0e-6_c_double
        x = 0.0_c_double
        st = rm_bfgs_fd(c_funloc(quad_value), c_null_ptr, x, 5_c_size_t, o, wk, rm_bfgs_fd_work_len(5_c_size_t), mn, d)
        call expect(st == RM_OK .and. maxval(abs(x(1:5) - want(1:5))) < 1.0e-6_c_double, 'bfgs_fd '//trim(key))
        call expect(mn%evaluations == mn%jacobians * 11, 'bfgs_fd evaluation count')
        o%gtol = 1.0e-11_c_double
      end if
    end do
    close (u)
    call expect(rows >= 20, 'bfgs reference rows read')
    ! invalid input: a work list that is too short
    x = 0.0_c_double
    st = rm_bfgs(c_funloc(quad_grad), c_null_ptr, x, 3_c_size_t, o, wk, 5_c_size_t, mn, d)
    call expect(rm_optimsmall_error_kind(st) == RM_INVALID_INPUT, 'bfgs short work is rejected')
    st = rm_lbfgs(c_funloc(quad_grad), c_null_ptr, x, 3_c_size_t, 0_c_size_t, o, wk, 100_c_size_t, mn, d)
    call expect(rm_optimsmall_error_kind(st) == RM_INVALID_INPUT, 'lbfgs zero history is rejected')
    ! single precision: n = 4 quadratic to 1e-4
    call test_bfgs_single()
  end subroutine test_bfgs

  subroutine test_bfgs_single()
    type(rm_error_detail) :: d
    type(rm_options_f32) :: o
    type(rm_minimum_f32) :: mn
    real(c_float) :: x(4), y(4), wk(512)
    real(c_double) :: xd(4), wd(512)
    type(rm_options) :: od
    type(rm_minimum) :: md
    integer(c_int32_t) :: st
    ! the double result is the reference for the float run
    st = rm_options_default(od, d)
    od%gtol = 1.0e-12_c_double
    xd = 0.0_c_double
    st = rm_bfgs(c_funloc(quad_grad), c_null_ptr, xd, 4_c_size_t, od, wd, rm_bfgs_work_len(4_c_size_t), md, d)
    st = rm_options_default_f32(o, d)
    o%gtol = 1.0e-4_c_float
    x = 0.0_c_float
    st = rm_bfgs_f32(c_funloc(quad_grad_f32), c_null_ptr, x, 4_c_size_t, o, wk, rm_bfgs_work_len(4_c_size_t), mn, d)
    call expect(st == RM_OK .and. maxval(abs(real(x, c_double) - xd)) < 1.0e-4_c_double, 'bfgs_f32')
    y = 0.0_c_float
    st = rm_bfgs_fd_f32(c_funloc(quad_value_f32), c_null_ptr, y, 4_c_size_t, o, wk, rm_bfgs_fd_work_len(4_c_size_t), mn, d)
    call expect(st == RM_OK .and. maxval(abs(real(y, c_double) - xd)) < 1.0e-3_c_double, 'bfgs_fd_f32')
    y = 0.0_c_float
    st = rm_lbfgs_f32(c_funloc(quad_grad_f32), c_null_ptr, y, 4_c_size_t, 10_c_size_t, o, wk, &
      rm_lbfgs_work_len(4_c_size_t, 10_c_size_t), mn, d)
    call expect(st == RM_OK .and. maxval(abs(real(y, c_double) - xd)) < 1.0e-4_c_double, 'lbfgs_f32')
  end subroutine test_bfgs_single

  function near(got, want, tol) result(ok)
    real(c_float), intent(in) :: got, want, tol
    logical :: ok
    ok = abs(got - want) <= tol
  end function near

end program check
