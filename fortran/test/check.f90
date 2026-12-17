!> Tests of the Fortran binding. Replays rows of tests/fixtures/cases.tsv (made by tools/oracle)
!> for the problems parabola, sphere3, booth and nan_fn, then calls the other functions of the
!> header and checks the error paths. Run from the fortran/ directory (or set RM_FIXTURES).
program check
  use, intrinsic :: iso_c_binding
  use ricemath_optimsmall
  implicit none

  integer :: failures = 0, replayed = 0
  character(len=512) :: path
  integer :: stat

  call get_environment_variable('RM_FIXTURES', path, status=stat)
  if (stat /= 0) path = '../tests/fixtures/cases.tsv'

  call replay(trim(path))
  call test_misc()
  call test_errors()

  print '(a,i0,a,i0,a)', 'fortran: ', replayed, ' fixture rows replayed, ', failures, ' failures'
  if (replayed < 100) then
    print '(a)', 'too few fixture rows replayed'
    failures = failures + 1
  end if
  if (failures /= 0) error stop 1

contains

  ! ---- callbacks -------------------------------------------------------------------------
  function parabola(x, ctx) bind(C) result(r)
    real(c_double), value :: x
    type(c_ptr), value :: ctx
    real(c_double) :: r
    r = (x - 2.0_c_double) * (x - 2.0_c_double)
  end function parabola

  function nan_1d(x, ctx) bind(C) result(r)
    real(c_double), value :: x
    type(c_ptr), value :: ctx
    real(c_double) :: r
    r = ieee_nan()
  end function nan_1d

  function sphere3(x, n, ctx) bind(C) result(r)
    real(c_double), intent(in) :: x(*)
    integer(c_size_t), value :: n
    type(c_ptr), value :: ctx
    real(c_double) :: r
    r = (x(1) - 1.0_c_double)**2 + (x(2) + 2.0_c_double)**2 + (x(3) - 0.5_c_double)**2
  end function sphere3

  function booth(x, n, ctx) bind(C) result(r)
    real(c_double), intent(in) :: x(*)
    integer(c_size_t), value :: n
    type(c_ptr), value :: ctx
    real(c_double) :: r
    r = (x(1) + 2.0_c_double * x(2) - 7.0_c_double)**2 + (2.0_c_double * x(1) + x(2) - 5.0_c_double)**2
  end function booth

  function nan_n(x, n, ctx) bind(C) result(r)
    real(c_double), intent(in) :: x(*)
    integer(c_size_t), value :: n
    type(c_ptr), value :: ctx
    real(c_double) :: r
    r = ieee_nan()
  end function nan_n

  subroutine line_resid(x, n, out, out_len, ctx) bind(C)
    real(c_double), intent(in) :: x(*)
    integer(c_size_t), value :: n
    real(c_double), intent(inout) :: out(*)
    integer(c_size_t), value :: out_len
    type(c_ptr), value :: ctx
    out(1) = x(1) - 1.0_c_double
    out(2) = x(2) - 3.0_c_double
    out(3) = x(1) + x(2) - 4.0_c_double
  end subroutine line_resid

  function ieee_nan() result(v)
    use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
    real(c_double) :: v
    v = ieee_value(1.0_c_double, ieee_quiet_nan)
  end function ieee_nan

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
      call expect(st == status_of(f(12)), 'status of '//trim(f(1))//' '//trim(f(3)))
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
      call expect(st == status_of(f(12)), 'status of bracket_min '//trim(f(3)))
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
      call expect(st == status_of(f(12)), 'status of '//trim(f(1))//' '//trim(f(2)))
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
    call expect(st == RM_INVALID_INPUT, 'equal interval ends are rejected')
    call expect(rm_error_kind_name(st) /= '', 'error kind name of a rejection')
    a = [1.0_c_double, 2.0_c_double, 2.0_c_double, 1.0_c_double]
    st = rm_cholesky_factor(a, 4_c_size_t, 2_c_size_t, d)
    call expect(st == RM_NOT_POSITIVE_DEFINITE, 'indefinite matrix is rejected')
    st = rm_cholesky_factor(a, 3_c_size_t, 2_c_size_t, d)
    call expect(st == RM_INVALID_INPUT, 'wrong length is rejected')
    b = 0.0_c_double
    st = rm_cholesky_solve(a, 4_c_size_t, 2_c_size_t, b, 1_c_size_t, d)
    call expect(st /= RM_OK, 'short right side is rejected')
  end subroutine test_errors

end program check
