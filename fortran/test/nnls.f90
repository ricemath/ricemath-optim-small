!> Replays tests/data/nnls.tsv through the Fortran binding of the NNLS functions, with the tolerances of
!> the Rust test (tests/nnls.rs), and checks one invalid input for each function.
!> Run from the fortran/ directory (or set RM_NNLS to the path of the file).
program nnls_test
  use, intrinsic :: iso_c_binding
  use ricemath_optimsmall
  implicit none

  integer, parameter :: maxn = 1024
  integer :: failures = 0, plain = 0, bounded = 0
  character(len=512) :: path
  integer :: stat

  call get_environment_variable('RM_NNLS', path, status=stat)
  if (stat /= 0) path = '../tests/data/nnls.tsv'
  call replay(trim(path))
  call test_invalid()
  print '(a,i0,a,i0,a,i0,a)', 'fortran nnls: ', plain, ' nnls rows, ', bounded, ' bounded rows, ', failures, ' failures'
  if (plain /= 80 .or. bounded /= 363) then
    print '(a)', 'expected 80 nnls rows and 363 bounded rows'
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
    character(len=8192) :: line
    character(len=4096) :: cell(10)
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
          if (k <= 10) cell(k) = line(start:i - 1)
          start = i + 1
        end if
      end do
      if (k < 10) cycle
      select case (trim(cell(1)))
      case ('nnls')
        plain = plain + 1
        call row_nnls(cell)
      case ('bounded')
        bounded = bounded + 1
        call row_bounded(cell)
      end select
    end do
    close (u)
  end subroutine replay

  subroutine row_nnls(cell)
    character(len=4096), intent(in) :: cell(10)
    real(c_double) :: a(maxn), b(maxn), wx(maxn), ww(maxn), x(maxn), y(maxn), work(maxn), sig(maxn), a2(maxn), b2(maxn)
    real(c_double) :: cov(maxn), cwork(maxn), sc, wr, res, res2, xmax, sol_sum
    integer :: m, n, na, nb, nx, nw, i, j
    integer(c_int32_t) :: st, iters
    integer(c_size_t) :: free, wl
    type(rm_error_detail) :: d

    read (cell(3), *) m
    read (cell(4), *) n
    call parse(trim(cell(5)), a, na)
    call parse(trim(cell(6)), b, nb)
    call parse(trim(cell(8)), wx, nx)
    call parse(trim(cell(9)), ww, nw)
    read (cell(10), *) wr
    wl = rm_nnls_work_len(int(m, c_size_t), int(n, c_size_t))
    x = 0.0_c_double
    work = 0.0_c_double
    st = rm_nnls(a, int(na, c_size_t), int(m, c_size_t), int(n, c_size_t), b, int(nb, c_size_t), x, &
                 int(n, c_size_t), work, wl, res, iters, free, d)
    call expect(st == 0, trim(cell(2)) // ' nnls status')
    sc = 0.0_c_double
    do j = 1, n
      sc = max(sc, sum(abs(a(j:m * n:n))))
    end do
    sc = sc * max(1.0_c_double, maxval(abs(b(1:m))))
    xmax = max(1.0_c_double, maxval(abs(wx(1:n))))
    do j = 1, n
      call expect(abs(x(j) - wx(j)) <= 1.0e-10_c_double * (abs(wx(j)) + 1.0e-10_c_double * xmax), &
                  trim(cell(2)) // ' nnls x')
      call expect(abs(work(j) - ww(j)) <= 1.0e-9_c_double * sc, trim(cell(2)) // ' nnls w')
    end do
    call expect(abs(res - wr) <= 1.0e-10_c_double * wr + 1.0e-13_c_double * sc, trim(cell(2)) // ' nnls residual')

    ! weighted: the same problem with sigma scales rows, so it must equal the prescaled problem
    do i = 1, m
      sig(i) = 1.0_c_double + real(mod(i, 3), c_double)
      b2(i) = b(i) / sig(i)
      do j = 1, n
        a2((i - 1) * n + j) = a((i - 1) * n + j) / sig(i)
      end do
    end do
    y = 0.0_c_double
    work = 0.0_c_double
    st = rm_nnls_weighted(a, int(na, c_size_t), int(m, c_size_t), int(n, c_size_t), b, int(nb, c_size_t), sig, &
                          int(m, c_size_t), y, int(n, c_size_t), work, wl, res2, iters, free, d)
    call expect(st == 0, trim(cell(2)) // ' weighted status')
    x = 0.0_c_double
    work = 0.0_c_double
    st = rm_nnls(a2, int(na, c_size_t), int(m, c_size_t), int(n, c_size_t), b2, int(nb, c_size_t), x, &
                 int(n, c_size_t), work, wl, res, iters, free, d)
    do j = 1, n
      call expect(abs(x(j) - y(j)) <= 1.0e-9_c_double * (abs(x(j)) + 1.0e-9_c_double * xmax), &
                  trim(cell(2)) // ' weighted x')
    end do
    call expect(abs(res - res2) <= 1.0e-9_c_double * res + 1.0e-12_c_double * sc, &
                trim(cell(2)) // ' weighted residual')

    ! covariance of the nnls solution: symmetric, positive diagonal when all unknowns are free
    if (all(x(1:n) > 0.0_c_double) .and. m > n .and. res > 0.0_c_double) then
      cov = 0.0_c_double
      st = rm_nnls_covariance(a, int(na, c_size_t), int(m, c_size_t), int(n, c_size_t), x, int(n, c_size_t), res, &
                              cov, int(n * n, c_size_t), cwork, int(2 * n * n, c_size_t), d)
      call expect(st == 0, trim(cell(2)) // ' covariance status')
      do j = 1, n
        call expect(cov((j - 1) * n + j) > 0.0_c_double, trim(cell(2)) // ' covariance diagonal')
      end do
    end if

    ! sum constraint: x >= 0 and the sum is the total, to 1e-6
    y = 0.0_c_double
    wl = rm_nnls_work_len(int(m + 1, c_size_t), int(n, c_size_t))
    st = rm_nnls_with_sum_constraint(a, int(na, c_size_t), int(m, c_size_t), int(n, c_size_t), b, int(nb, c_size_t), &
                                     2.0_c_double, y, int(n, c_size_t), work, wl, res2, iters, free, d)
    call expect(st == 0, trim(cell(2)) // ' sum constraint status')
    sol_sum = sum(y(1:n))
    call expect(abs(sol_sum - 2.0_c_double) < 1.0e-6_c_double .and. all(y(1:n) >= 0.0_c_double), &
                trim(cell(2)) // ' sum constraint holds')
  end subroutine row_nnls

  subroutine row_bounded(cell)
    character(len=4096), intent(in) :: cell(10)
    real(c_double) :: a(maxn), b(maxn), lo(maxn), hi(maxn), wx(maxn), x(maxn), work(maxn), res, wr
    integer :: m, n, na, nb, nl, nh, j, semi
    integer(c_int32_t) :: st, iters
    integer(c_size_t) :: free, wl
    type(rm_error_detail) :: d

    read (cell(3), *) m
    read (cell(4), *) n
    call parse(trim(cell(5)), a, na)
    call parse(trim(cell(6)), b, nb)
    semi = index(cell(7), ';')
    call parse(cell(7)(1:semi - 1), lo, nl)
    call parse(trim(cell(7)(semi + 1:)), hi, nh)
    call parse(trim(cell(8)), wx, nb)
    read (cell(10), *) wr
    wl = rm_nnls_work_len(int(m, c_size_t), int(n, c_size_t))
    x = 0.0_c_double
    st = rm_bounded_least_squares(a, int(na, c_size_t), int(m, c_size_t), int(n, c_size_t), b, int(m, c_size_t), &
                                  lo, int(nl, c_size_t), hi, int(nh, c_size_t), x, int(n, c_size_t), work, wl, &
                                  res, iters, free, d)
    call expect(st == 0, trim(cell(2)) // ' bounded status')
    do j = 1, n
      call expect(x(j) >= lo(j) .and. x(j) <= hi(j), trim(cell(2)) // ' bounded range')
      call expect(abs(x(j) - wx(j)) <= 1.0e-9_c_double * (1.0_c_double + abs(wx(j))), trim(cell(2)) // ' bounded x')
    end do
    call expect(abs(res - wr) <= 1.0e-9_c_double * (abs(wr) + 1.0e-12_c_double), trim(cell(2)) // ' bounded residual')
  end subroutine row_bounded

  subroutine test_invalid()
    real(c_double) :: a(4), b(2), x(2), work(32), sigma(2), lo(2), hi(2), res
    integer(c_int32_t) :: st, iters
    integer(c_size_t) :: free
    type(rm_error_detail) :: d
    a = [1.0_c_double, 0.0_c_double, 0.0_c_double, 1.0_c_double]
    b = [1.0_c_double, 1.0_c_double]
    x = 0.0_c_double
    sigma = [-1.0_c_double, 1.0_c_double]
    lo = [2.0_c_double, 0.0_c_double]
    hi = [1.0_c_double, 1.0_c_double]
    st = rm_nnls(a, 4_c_size_t, 0_c_size_t, 2_c_size_t, b, 2_c_size_t, x, 2_c_size_t, work, 32_c_size_t, res, iters, free, d)
    call expect(iand(st, 255_c_int32_t) == RM_INVALID_INPUT, 'nnls invalid m')
    st = rm_nnls_weighted(a, 4_c_size_t, 2_c_size_t, 2_c_size_t, b, 2_c_size_t, sigma, 2_c_size_t, x, 2_c_size_t, work, &
                          32_c_size_t, res, iters, free, d)
    call expect(iand(st, 255_c_int32_t) == RM_INVALID_INPUT, 'nnls_weighted invalid sigma')
    st = rm_bounded_least_squares(a, 4_c_size_t, 2_c_size_t, 2_c_size_t, b, 2_c_size_t, lo, 2_c_size_t, hi, 2_c_size_t, &
                                  x, 2_c_size_t, work, 32_c_size_t, res, iters, free, d)
    call expect(iand(st, 255_c_int32_t) == RM_INVALID_INPUT, 'bounded_least_squares invalid bounds')
    st = rm_nnls_with_sum_constraint(a, 4_c_size_t, 2_c_size_t, 2_c_size_t, b, 2_c_size_t, -1.0_c_double, x, &
                                     2_c_size_t, work, 32_c_size_t, res, iters, free, d)
    call expect(iand(st, 255_c_int32_t) == RM_INVALID_INPUT, 'nnls_with_sum_constraint invalid total')
    st = rm_nnls_covariance(a, 4_c_size_t, 0_c_size_t, 2_c_size_t, x, 2_c_size_t, 1.0_c_double, work, 4_c_size_t, &
                            work(9:), 8_c_size_t, d)
    call expect(iand(st, 255_c_int32_t) == RM_INVALID_INPUT, 'nnls_covariance invalid m')
  end subroutine test_invalid

end program nnls_test
