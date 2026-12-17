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

  function ieee_nan() result(v)
    use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
    real(c_double) :: v
    v = ieee_value(1.0_c_double, ieee_quiet_nan)
  end function ieee_nan

end module check_callbacks
