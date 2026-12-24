!> Replays tests/data/calibration_curves.tsv through the Fortran binding of the calibration curves,
!> with the tolerances of the Rust test, and checks one invalid curve code.
!> Run from the fortran/ directory (or set RM_CURVES to the path of the file).
program curves
  use, intrinsic :: iso_c_binding
  use ricemath_optimsmall
  implicit none

  integer, parameter :: maxn = 64
  integer :: failures = 0, rows = 0, values = 0
  character(len=512) :: path
  integer :: stat

  call get_environment_variable('RM_CURVES', path, status=stat)
  if (stat /= 0) path = '../tests/data/calibration_curves.tsv'
  call replay(trim(path))
  call test_single()
  call test_invalid()
  print '(a,i0,a,i0,a)', 'fortran curves: ', rows, ' rows replayed, ', failures, ' failures'
  if (values /= 24) then
    print '(a)', 'expected 24 value rows'
    failures = failures + 1
  end if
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

  function near(got, want, rel, floor) result(ok)
    real(c_double), intent(in) :: got, want, rel, floor
    logical :: ok
    ok = abs(got - want) <= rel * abs(want) + floor
  end function near

  !> Split a comma list into numbers; an empty text gives n = 0.
  subroutine parse(s, v, n)
    character(len=*), intent(in) :: s
    real(c_double), intent(out) :: v(maxn)
    integer, intent(out) :: n
    integer :: i, start
    logical :: split
    v = 0.0_c_double
    n = 0
    if (len_trim(s) == 0) return
    start = 1
    do i = 1, len_trim(s) + 1
      split = i > len_trim(s)
      if (.not. split) split = s(i:i) == ','
      if (split) then
        n = n + 1
        read (s(start:i - 1), *) v(n)
        start = i + 1
      end if
    end do
  end subroutine parse

  subroutine replay(file)
    character(len=*), intent(in) :: file
    character(len=4096) :: line
    character(len=2048) :: cell(9)
    integer :: u, ios, i, start, k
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
      cell = ''
      k = 0
      start = 1
      do i = 1, len_trim(line) + 1
        if (i > len_trim(line) .or. line(i:i) == achar(9)) then
          k = k + 1
          if (k <= 9) cell(k) = line(start:i - 1)
          start = i + 1
        end if
      end do
      if (k < 9 .or. trim(cell(1)) == 'kind') cycle
      call row(cell)
    end do
    close (u)
  end subroutine replay

  subroutine row(cell)
    character(len=2048), intent(in) :: cell(9)
    real(c_double) :: c(maxn, 7), g(maxn), p(maxn), cov(maxn), work(maxn * 8)
    integer :: n(7), j, code, np
    integer(c_int32_t) :: st, curve
    integer(c_size_t) :: wl
    real(c_double) :: out, sd, scale
    type(rm_error_detail) :: d
    type(rm_options) :: o
    type(rm_minimum) :: m

    do j = 1, 7
      call parse(trim(cell(j + 2)), c(:, j), n(j))
    end do
    select case (trim(cell(2)))
    case ('logistic4')
      curve = 0
    case ('logistic5')
      curve = 1
    case default
      curve = 2
    end select
    np = n(1)
    rows = rows + 1
    code = -1
    select case (trim(cell(1)))
    case ('value')
      values = values + 1
      g = 0.0_c_double
      st = rm_curve_gradient(curve, c(:, 1), int(np, c_size_t), c(1, 2), g, int(np, c_size_t), sd, d)
      call expect(st == 0, 'gradient status')
      st = rm_curve_value(curve, c(:, 1), int(np, c_size_t), c(1, 2), out, d)
      call expect(st == 0 .and. near(out, c(1, 7), 1.0e-13_c_double, 1.0e-14_c_double), 'value')
      call expect(near(sd, c(1, 7), 1.0e-13_c_double, 1.0e-14_c_double), 'gradient value')
      scale = maxval(abs(c(2:np + 1, 7)))
      do j = 1, np
        call expect(near(g(j), c(j + 1, 7), 1.0e-11_c_double, 1.0e-13_c_double * scale), 'gradient')
      end do
    case ('inverse')
      st = rm_curve_inverse(curve, c(:, 1), int(np, c_size_t), c(1, 3), out, d)
      call expect(st == 0 .and. near(out, c(1, 7), 1.0e-9_c_double, 0.0_c_double), 'inverse')
    case ('value_u')
      st = rm_curve_value_u(curve, c(:, 1), int(np, c_size_t), c(:, 5), int(n(5), c_size_t), c(1, 2), out, sd, d)
      call expect(st == 0 .and. near(out, c(1, 7), 1.0e-13_c_double, 1.0e-14_c_double) &
                  .and. near(sd, c(2, 7), 1.0e-9_c_double, 1.0e-14_c_double), 'value_u')
    case ('inverse_u')
      st = rm_curve_inverse_u(curve, c(:, 1), int(np, c_size_t), c(:, 5), int(n(5), c_size_t), c(1, 3), c(1, 6), &
                              out, sd, d)
      call expect(st == 0 .and. near(out, c(1, 7), 1.0e-9_c_double, 0.0_c_double) &
                  .and. near(sd, c(2, 7), 1.0e-7_c_double, 0.0_c_double), 'inverse_u')
    case ('half')
      st = rm_curve_half_response(curve, c(:, 1), int(np, c_size_t), out, d)
      call expect(st == 0 .and. near(out, c(1, 7), 1.0e-10_c_double, 0.0_c_double), 'half')
    case ('half_u')
      st = rm_curve_half_response_u(curve, c(:, 1), int(np, c_size_t), c(:, 5), int(n(5), c_size_t), out, sd, d)
      call expect(st == 0 .and. near(out, c(1, 7), 1.0e-10_c_double, 0.0_c_double) &
                  .and. near(sd, c(2, 7), 1.0e-7_c_double, 0.0_c_double), 'half_u')
    case ('fit_exact')
      p = 0.0_c_double
      st = rm_curve_start(curve, c(:, 2), int(n(2), c_size_t), c(:, 3), int(n(3), c_size_t), p, int(np, c_size_t), d)
      call expect(st == 0, 'start')
      st = rm_options_default(o, d)
      o%xtol_abs = 1.0e-13_c_double
      o%xtol_rel = 1.0e-13_c_double
      wl = rm_curve_work_len(curve, int(n(2), c_size_t))
      call expect(wl > 0 .and. wl <= size(work), 'work length')
      st = rm_curve_fit(curve, c(:, 2), int(n(2), c_size_t), c(:, 3), int(n(3), c_size_t), c(:, 4), &
                        int(n(4), c_size_t), p, int(np, c_size_t), o, work, wl, m, d)
      call expect(st == 0, 'fit status')
      do j = 1, np
        call expect(near(p(j), c(j, 7), 1.0e-6_c_double, 1.0e-6_c_double), 'fit parameter')
      end do
      cov = 0.0_c_double
      st = rm_curve_covariance(curve, c(:, 2), int(n(2), c_size_t), c(:, 4), int(n(4), c_size_t), p, &
                               int(np, c_size_t), m%value, cov, int(np * np, c_size_t), work, wl, d)
      call expect(st == 0 .or. st == RM_NOT_POSITIVE_DEFINITE .or. st == RM_NON_FINITE_VALUE, 'covariance status')
    case default
      rows = rows - 1
    end select
    code = code + 1
  end subroutine row

  subroutine test_single()
    real(c_float) :: p(4), y, x
    integer(c_int32_t) :: st
    type(rm_error_detail) :: d
    p = [0.05_c_float, 1.3_c_float, 0.9_c_float, 3.2_c_float]
    st = rm_curve_value_f32(0_c_int32_t, p, 4_c_size_t, 1.5_c_float, y, d)
    call expect(st == 0, 'f32 value')
    st = rm_curve_inverse_f32(0_c_int32_t, p, 4_c_size_t, y, x, d)
    call expect(st == 0 .and. abs(x - 1.5_c_float) <= 1.0e-3_c_float * 1.5_c_float, 'f32 round trip')
  end subroutine test_single

  subroutine test_invalid()
    real(c_double) :: p(4), y
    integer(c_int32_t) :: st
    type(rm_error_detail) :: d
    p = [0.05_c_double, 1.3_c_double, 0.9_c_double, 3.2_c_double]
    st = rm_curve_value(9_c_int32_t, p, 4_c_size_t, 1.0_c_double, y, d)
    call expect(iand(st, 255_c_int32_t) == RM_INVALID_INPUT, 'invalid curve code')
  end subroutine test_invalid

end program curves
