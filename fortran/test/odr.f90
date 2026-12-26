!> Replays the york case of tests/data/odr.tsv through the Fortran binding of the fits with errors in x and y,
!> with the tolerances of the Rust test, and checks one invalid input.
!> Run from the fortran/ directory (or set RM_ODR to the path of the file).
program odr
  use, intrinsic :: iso_c_binding
  use ricemath_optimsmall
  implicit none

  integer, parameter :: n = 10
  integer :: failures = 0
  real(c_double) :: x(n), y(n), sx(n), sy(n), start(2), beta_ref(2), s_ref
  character(len=512) :: path
  integer :: stat

  call get_environment_variable('RM_ODR', path, status=stat)
  if (stat /= 0) path = '../tests/data/odr.tsv'
  call load(trim(path))
  call test_fit(0, 1.0e-9_c_double)
  call test_fit(1, 1.0e-6_c_double)
  call test_fit(2, 1.0e-9_c_double)
  call test_fixed_model()
  call test_invalid()
  call test_work_len()
  print '(a,i0,a)', 'fortran odr: ', failures, ' failures'
  if (failures /= 0) error stop 1

contains

  subroutine expect(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', 'FAIL: ', what
    end if
  end subroutine expect

  function near(got, want, rel) result(ok)
    real(c_double), intent(in) :: got, want, rel
    logical :: ok
    ok = abs(got - want) <= rel * abs(want)
  end function near

  subroutine load(file)
    character(len=*), intent(in) :: file
    character(len=4096) :: line
    integer :: unit, ios, tab
    open (newunit=unit, file=file, status='old', action='read', iostat=ios)
    if (ios /= 0) error stop 2
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:6) /= 'york' // char(9)) cycle
      tab = index(line(7:), char(9)) + 6
      select case (line(7:tab - 1))
      case ('x'); read (line(tab + 1:), *) x
      case ('y'); read (line(tab + 1:), *) y
      case ('sx'); read (line(tab + 1:), *) sx
      case ('sy'); read (line(tab + 1:), *) sy
      case ('start'); read (line(tab + 1:), *) start
      case ('beta'); read (line(tab + 1:), *) beta_ref
      case ('s'); read (line(tab + 1:), *) s_ref
      end select
    end do
    close (unit)
  end subroutine load

  !> The line b(1) + b(2) x, as a bind(C) callback.
  subroutine line_model(xp, m, bp, p, outp, q, ctx) bind(C)
    type(c_ptr), value :: xp, bp, outp, ctx
    integer(c_size_t), value :: m, p, q
    real(c_double), pointer :: xv(:), b(:), o(:)
    call c_f_pointer(xp, xv, [int(m)])
    call c_f_pointer(bp, b, [int(p)])
    call c_f_pointer(outp, o, [int(q)])
    o(1) = b(1) + b(2) * xv(1)
  end subroutine line_model

  subroutine line_deriv(xp, m, bp, p, gp, glen, xdp, xdlen, ctx) bind(C)
    type(c_ptr), value :: xp, bp, gp, xdp, ctx
    integer(c_size_t), value :: m, p, glen, xdlen
    real(c_double), pointer :: xv(:), b(:), g(:), xd(:)
    call c_f_pointer(xp, xv, [int(m)])
    call c_f_pointer(bp, b, [int(p)])
    call c_f_pointer(gp, g, [int(glen)])
    call c_f_pointer(xdp, xd, [int(xdlen)])
    g(1) = 1.0_c_double
    g(2) = xv(1)
    xd(1) = b(2)
  end subroutine line_deriv

  function tight() result(o)
    type(rm_options) :: o
    type(rm_error_detail) :: d
    integer(c_int32_t) :: st
    st = rm_options_default(o, d)
    o%xtol_abs = 1.0e-14_c_double
    o%xtol_rel = 1.0e-14_c_double
    o%ftol_abs = 0.0_c_double
    o%ftol_rel = 1.0e-15_c_double
  end function tight

  !> variant 0: analytic derivatives, 1: finite differences, 2: implicit form with the same line.
  subroutine test_fit(variant, rel)
    integer, intent(in) :: variant
    real(c_double), intent(in) :: rel
    real(c_double) :: beta(2), delta(n), cov(4), work(2000)
    type(rm_options) :: o
    type(rm_odr) :: out
    type(rm_error_detail) :: d
    integer(c_int32_t) :: st
    integer(c_size_t) :: wl
    o = tight()
    beta = start
    wl = rm_odr_work_len(int(n, c_size_t), 2_c_size_t, 1_c_size_t, 1_c_size_t)
    call expect(wl <= size(work), 'work length fits')
    if (variant == 1) then
      st = rm_odr_fit_fd(c_funloc(line_model), c_null_ptr, int(n, c_size_t), 1_c_size_t, 1_c_size_t, x, &
                         int(n, c_size_t), y, int(n, c_size_t), sx, int(n, c_size_t), sy, int(n, c_size_t), &
                         beta, 2_c_size_t, delta, int(n, c_size_t), cov, 4_c_size_t, o, work, wl, out, d)
    else if (variant == 2) then
      st = rm_odr_fixed(c_funloc(line_model), c_funloc(line_deriv), c_null_ptr, int(n, c_size_t), 1_c_size_t, &
                        1_c_size_t, x, int(n, c_size_t), y, int(n, c_size_t), sx, int(n, c_size_t), sy, &
                        int(n, c_size_t), [0_c_int8_t, 0_c_int8_t], 2_c_size_t, [0.0_c_double], 0_c_size_t, &
                        [0.0_c_double], 0_c_size_t, beta, 2_c_size_t, delta, int(n, c_size_t), cov, 4_c_size_t, &
                        o, work, wl, out, d)
    else
      st = rm_odr_fit(c_funloc(line_model), c_funloc(line_deriv), c_null_ptr, int(n, c_size_t), 1_c_size_t, &
                      1_c_size_t, x, int(n, c_size_t), y, int(n, c_size_t), sx, int(n, c_size_t), sy, &
                      int(n, c_size_t), beta, 2_c_size_t, delta, int(n, c_size_t), cov, 4_c_size_t, o, work, wl, &
                      out, d)
    end if
    call expect(st == 0, 'odr status')
    call expect(near(beta(1), beta_ref(1), rel) .and. near(beta(2), beta_ref(2), rel), 'odr beta')
    call expect(near(out%s, s_ref, rel), 'odr s')
    call expect(out%dof == n - 2, 'odr dof')
  end subroutine test_fit

  !> The library fixed model 0 is the same line, so no callback is needed.
  subroutine test_fixed_model()
    real(c_double) :: beta(2), delta(n), cov(4), work(2000)
    type(rm_options) :: o
    type(rm_odr) :: out
    type(rm_error_detail) :: d
    integer(c_int32_t) :: st
    o = tight()
    beta = start
    st = rm_odr_fit_model(0_c_int32_t, int(n, c_size_t), x, int(n, c_size_t), y, int(n, c_size_t), sx, &
                          int(n, c_size_t), sy, int(n, c_size_t), beta, 2_c_size_t, delta, int(n, c_size_t), &
                          cov, 4_c_size_t, o, work, 2000_c_size_t, out, d)
    call expect(st == 0, 'fit_model status')
    call expect(near(beta(1), beta_ref(1), 1.0e-6_c_double) .and. near(beta(2), beta_ref(2), 1.0e-6_c_double), &
                'fit_model beta')
  end subroutine test_fixed_model

  !> A model number that does not exist gives the invalid input status and no stop.
  subroutine test_invalid()
    real(c_double) :: beta(2), delta(n), cov(4), work(2000)
    type(rm_options) :: o
    type(rm_odr) :: out
    type(rm_error_detail) :: d
    integer(c_int32_t) :: st
    o = tight()
    beta = start
    st = rm_odr_fit_model(99_c_int32_t, int(n, c_size_t), x, int(n, c_size_t), y, int(n, c_size_t), sx, &
                          int(n, c_size_t), sy, int(n, c_size_t), beta, 2_c_size_t, delta, int(n, c_size_t), &
                          cov, 4_c_size_t, o, work, 2000_c_size_t, out, d)
    print *, st, d%code, d%expected, d%found, d%field(1:8)
    call expect(st == RM_INVALID_INPUT, 'invalid model number')
  end subroutine test_invalid

  subroutine test_work_len()
    call expect(rm_odr_work_len(10_c_size_t, 2_c_size_t, 1_c_size_t, 1_c_size_t) == &
                10 + 2 * 4 + 4 * 2 + 1 + 2 + 3 + 2 * 2 + 3 + 2, 'odr_work_len formula')
  end subroutine test_work_len

end program odr
