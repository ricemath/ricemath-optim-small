!> Callbacks with bind(C) for the tests (bind(C) is not allowed on internal procedures).
module check_callbacks
  use, intrinsic :: iso_c_binding
  implicit none
  public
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

  subroutine line_jac(x, n, out, out_len, ctx) bind(C)
    real(c_double), intent(in) :: x(*)
    integer(c_size_t), value :: n
    real(c_double), intent(inout) :: out(*)
    integer(c_size_t), value :: out_len
    type(c_ptr), value :: ctx
    ! row-major 3 x 2, the layout of the C library
    out(1:6) = [1.0_c_double, 0.0_c_double, 0.0_c_double, 1.0_c_double, 1.0_c_double, 1.0_c_double]
  end subroutine line_jac

  function parabola_f32(x, ctx) bind(C) result(r)
    real(c_float), value :: x
    type(c_ptr), value :: ctx
    real(c_float) :: r
    r = (x - 2.0_c_float) * (x - 2.0_c_float)
  end function parabola_f32

  function nan_1d_f32(x, ctx) bind(C) result(r)
    real(c_float), value :: x
    type(c_ptr), value :: ctx
    real(c_float) :: r
    r = real(ieee_nan(), c_float)
  end function nan_1d_f32

  function sphere3_f32(x, n, ctx) bind(C) result(r)
    real(c_float), intent(in) :: x(*)
    integer(c_size_t), value :: n
    type(c_ptr), value :: ctx
    real(c_float) :: r
    r = (x(1) - 1.0_c_float)**2 + (x(2) + 2.0_c_float)**2 + (x(3) - 0.5_c_float)**2
  end function sphere3_f32

  function booth_f32(x, n, ctx) bind(C) result(r)
    real(c_float), intent(in) :: x(*)
    integer(c_size_t), value :: n
    type(c_ptr), value :: ctx
    real(c_float) :: r
    r = (x(1) + 2.0_c_float * x(2) - 7.0_c_float)**2 + (2.0_c_float * x(1) + x(2) - 5.0_c_float)**2
  end function booth_f32

  function nan_n_f32(x, n, ctx) bind(C) result(r)
    real(c_float), intent(in) :: x(*)
    integer(c_size_t), value :: n
    type(c_ptr), value :: ctx
    real(c_float) :: r
    r = real(ieee_nan(), c_float)
  end function nan_n_f32

  subroutine line_resid_f32(x, n, out, out_len, ctx) bind(C)
    real(c_float), intent(in) :: x(*)
    integer(c_size_t), value :: n
    real(c_float), intent(inout) :: out(*)
    integer(c_size_t), value :: out_len
    type(c_ptr), value :: ctx
    out(1) = x(1) - 1.0_c_float
    out(2) = x(2) - 3.0_c_float
    out(3) = x(1) + x(2) - 4.0_c_float
  end subroutine line_resid_f32

  subroutine line_jac_f32(x, n, out, out_len, ctx) bind(C)
    real(c_float), intent(in) :: x(*)
    integer(c_size_t), value :: n
    real(c_float), intent(inout) :: out(*)
    integer(c_size_t), value :: out_len
    type(c_ptr), value :: ctx
    ! row-major 3 x 2, the layout of the C library
    out(1:6) = [1.0_c_float, 0.0_c_float, 0.0_c_float, 1.0_c_float, 1.0_c_float, 1.0_c_float]
  end subroutine line_jac_f32

  !> The reference quadratic of tests/data/bfgs.tsv: A(i,i) = 10 + i - 1, A(i,j) = 1 / (1 + |i - j|), b(i) = (-1)^(i-1) i / 3.
  function quad_grad(x, n, g, ctx) bind(C) result(r)
    real(c_double), intent(in) :: x(*)
    integer(c_size_t), value :: n
    real(c_double), intent(inout) :: g(*)
    type(c_ptr), value :: ctx
    real(c_double) :: r
    integer :: i, j
    real(c_double) :: ax, b
    r = 0.0_c_double
    do i = 1, int(n)
      ax = 0.0_c_double
      do j = 1, int(n)
        if (i == j) then
          ax = ax + (9.0_c_double + real(i, c_double)) * x(j)
        else
          ax = ax + x(j) / (1.0_c_double + real(abs(i - j), c_double))
        end if
      end do
      b = real(i, c_double) / 3.0_c_double
      if (mod(i, 2) == 0) b = -b
      g(i) = ax - b
      r = r + x(i) * (0.5_c_double * ax - b)
    end do
  end function quad_grad

  function quad_value(x, n, ctx) bind(C) result(r)
    real(c_double), intent(in) :: x(*)
    integer(c_size_t), value :: n
    type(c_ptr), value :: ctx
    real(c_double) :: r
    real(c_double) :: g(32)
    r = quad_grad(x, n, g, ctx)
  end function quad_value

  !> The reference quadratic of tests/data/bfgs.tsv: A(i,i) = 10 + i - 1, A(i,j) = 1 / (1 + |i - j|), b(i) = (-1)^(i-1) i / 3.
  function quad_grad_f32(x, n, g, ctx) bind(C) result(r)
    real(c_float), intent(in) :: x(*)
    integer(c_size_t), value :: n
    real(c_float), intent(inout) :: g(*)
    type(c_ptr), value :: ctx
    real(c_float) :: r
    integer :: i, j
    real(c_float) :: ax, b
    r = 0.0_c_float
    do i = 1, int(n)
      ax = 0.0_c_float
      do j = 1, int(n)
        if (i == j) then
          ax = ax + (9.0_c_float + real(i, c_float)) * x(j)
        else
          ax = ax + x(j) / (1.0_c_float + real(abs(i - j), c_float))
        end if
      end do
      b = real(i, c_float) / 3.0_c_float
      if (mod(i, 2) == 0) b = -b
      g(i) = ax - b
      r = r + x(i) * (0.5_c_float * ax - b)
    end do
  end function quad_grad_f32

  function quad_value_f32(x, n, ctx) bind(C) result(r)
    real(c_float), intent(in) :: x(*)
    integer(c_size_t), value :: n
    type(c_ptr), value :: ctx
    real(c_float) :: r
    real(c_float) :: g(32)
    r = quad_grad_f32(x, n, g, ctx)
  end function quad_value_f32

  function ieee_nan() result(v)
    use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
    real(c_double) :: v
    v = ieee_value(1.0_c_double, ieee_quiet_nan)
  end function ieee_nan

end module check_callbacks
