package Math::RiceMath::OptimSmall;
use 5.020;
use strict;
use warnings;
use Exporter qw(import);
use Symbol   qw(qualify_to_ref);
use Math::RiceMath::OptimSmall::FFI;
our $VERSION = 'v0.1.2';
our @EXPORT_OK;
my @table = map { [ split /[|]/xms, $_ ] } split /\n/xms, <<'TABLE';
golden|f a b options|1 ctx a b options res|Scalar
bracket_min|f a b options|1 ctx a b options res|Bracket
brent_min|f a b options|1 ctx a b options res|Scalar
gradient_richardson|f x g|2 ctx +x #x +g #g evals|count
derivative_richardson|f x|1 ctx x val evals|derivative
gradient_fd|f x g|2 ctx +x #x +g #g evals|count
jacobian_fd|f x r0 jac work|3 ctx +x #x +r0 #r0 +jac #jac +work #work evals|count
hessian_fd|f x hess|2 ctx +x #x +hess #hess evals|count
cholesky_factor|a n|+a #a n|none
cholesky_solve|l n b|+l #l n +b #b|none
cholesky_logdet|l n|+l #l n val|value
cholesky_inverse|l n out|+l #l n +out #out|none
cholesky_rank1_update|l n v|+l #l n +v #v|none
covariance|jac m n cost cov work|+jac #jac m n cost +cov #cov +work #work|none
covariance_unscaled|jac m n cov work|+jac #jac m n +cov #cov +work #work|none
standard_errors|cov n se|+cov #cov n +se #se|none
correlation|cov n corr|+cov #cov n +corr #corr|none
lm_work_len|m n|m n|size
lm_robust_work_len|m n|m n|size
nelder_mead_work_len|n|n|size
powell_work_len|n|n|size
bfgs_work_len|n|n|size
bfgs_fd_work_len|n|n|size
lbfgs_work_len|n history|n history|size
bfgs|f x options work|4 ctx +x #x options +work #work res|Minimum
bfgs_fd|f x options work|2 ctx +x #x options +work #work res|Minimum
lbfgs|f x history options work|4 ctx +x #x history options +work #work res|Minimum
levenberg_marquardt|residual jacobian x m options work|3:residual 3:jacobian ctx +x #x m options +work #work res|Minimum
levenberg_marquardt_weighted|residual jacobian weights x m options work|3:residual 3:jacobian ctx +weights #weights +x #x m options +work #work res|Minimum
levenberg_marquardt_fd|residual x m options work|3:residual ctx +x #x m options +work #work res|Minimum
levenberg_marquardt_robust|residual jacobian loss f_scale x m options work|3:residual 3:jacobian ctx loss f_scale +x #x m options +work #work res|Minimum
nelder_mead|f x options work|2 ctx +x #x options +work #work res|Minimum
nelder_mead_bounded|f x lower upper options work|2 ctx +x #x +lower #lower +upper #upper options +work #work res|Minimum
powell|f x options work|2 ctx +x #x options +work #work res|Minimum
powell_bounded|f x lower upper options work|2 ctx +x #x +lower #lower +upper #upper options +work #work res|Minimum
nnls|a m n b x work|+a #a m n +b #b +x #x +work #work rnorm iters free|Nnls
nnls_weighted|a m n b sigma x work|+a #a m n +b #b +sigma #sigma +x #x +work #work rnorm iters free|Nnls
bounded_least_squares|a m n b lower upper x work|+a #a m n +b #b +lower #lower +upper #upper +x #x +work #work rnorm iters free|Nnls
nnls_covariance|a m n x residual_norm cov work|+a #a m n +x #x residual_norm +cov #cov +work #work|none
nnls_with_sum_constraint|a m n b total x work|+a #a m n +b #b total +x #x +work #work rnorm iters free|Nnls
nnls_work_len|m n|m n|size
curve_work_len|curve m|curve m|size
curve_value|curve p x|curve +p #p x val|value
curve_gradient|curve p x grad|curve +p #p x +grad #grad val|value
curve_start|curve x y p|curve +x #x +y #y +p #p|none
curve_fit|curve x y weights p options work|curve +x #x +y #y +weights #weights +p #p options +work #work res|Minimum:p
curve_covariance|curve x weights p cost cov work|curve +x #x +weights #weights +p #p cost +cov #cov +work #work|none
curve_value_u|curve p cov x|curve +p #p +cov #cov x val sd|pair
curve_inverse|curve p y|curve +p #p y val|value
curve_inverse_u|curve p cov y sigma_y|curve +p #p +cov #cov y sigma_y val sd|pair
curve_half_response|curve p|curve +p #p val|value
curve_half_response_u|curve p cov|curve +p #p +cov #cov val sd|pair
odr_fit|model deriv n m q x y sigma_x sigma_y beta delta cov options work|5 6 ctx n m q +x #x +y #y +sigma_x #sigma_x +sigma_y #sigma_y +beta #beta +delta #delta +cov #cov options +work #work res|Odr
odr_fit_fd|model n m q x y sigma_x sigma_y beta delta cov options work|5 ctx n m q +x #x +y #y +sigma_x #sigma_x +sigma_y #sigma_y +beta #beta +delta #delta +cov #cov options +work #work res|Odr
odr_fit_implicit|model deriv n m q x y sigma_x sigma_y beta delta cov options work|5 6 ctx n m q +x #x +y #y +sigma_x #sigma_x +sigma_y #sigma_y +beta #beta +delta #delta +cov #cov options +work #work res|Odr
odr_fixed|model deriv n m q x y sigma_x sigma_y fixed lower upper beta delta cov options work|5 6 ctx n m q +x #x +y #y +sigma_x #sigma_x +sigma_y #sigma_y fixed #fixed +lower #lower +upper #upper +beta #beta +delta #delta +cov #cov options +work #work res|Odr
odr_fit_cov|model deriv n m q x y err_cov beta delta cov options work|5 6 ctx n m q +x #x +y #y +err_cov #err_cov +beta #beta +delta #delta +cov #cov options +work #work res|Odr
odr_fit_model|model_id n x y sigma_x sigma_y beta delta cov options work|model_id n +x #x +y #y +sigma_x #sigma_x +sigma_y #sigma_y +beta #beta +delta #delta +cov #cov options +work #work res|Odr
odr_work_len|n p m q|n p m q|size
TABLE

for my $row (@table) {
    for my $single ( $row->[0] =~ /\Aodr_/xms ? (0) : ( 0, 1 ) ) {
        my $name = $row->[0] . ( $single ? '_f32' : q{} );
        push @EXPORT_OK, $name;
        *{ qualify_to_ref( $name, __PACKAGE__ ) } = sub {
            return Math::RiceMath::OptimSmall::FFI::invoke( $row, $single, @_ );
        };
    }
}
1;
__END__
=head1 NAME

Math::RiceMath::OptimSmall - Function minimization, nonlinear least squares and matrix helpers

=head1 VERSION

Version v0.1.1.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::OptimSmall qw(golden brent_min derivative_richardson);
    my $minimum = golden( sub { ( $_[0] - 2 )**2 }, 0, 4 );
    printf "golden x = %.2f\n", $minimum->{x};
    my $brent = brent_min( sub { ( $_[0] - 1 )**2 }, -3, 3 );
    printf "brent_min x = %.2f\n", $brent->{x};
    my $slope = derivative_richardson( sub { $_[0]**2 }, 2 );
    printf "slope = %.2f\n", $slope->{value};

This prints C<golden x = 2.00>, C<brent_min x = 1.00> and C<slope = 4.00> on separate lines.

=head1 DESCRIPTION

This module finds function minima and fits nonlinear least-squares models. It also calculates derivatives, covariance and Cholesky matrix operations. It calls the verified Rust core through the C shared library C<ricemath-optim-small-capi> via L<FFI::Platypus>. It supports small, dense problems.

=head1 INSTALLATION

Use Perl 5.20 or newer and C<FFI::Platypus> 2.00 or newer. Install the prebuilt C<ricemath-optim-small-capi> shared library from L<https://github.com/ricemath/ricemath-optim-small/releases>. Put it in a system library directory. Or set C<RICEMATH_OPTIMSMALL_LIB> to its full path. Then install the Perl distribution:

    cpanm Math::RiceMath::OptimSmall

C<RICEMATH_OPTIM_SMALL_LIB> is also accepted. C<RICEMATH_OPTIMSMALL_LIB> takes priority. The loader also checks optional Alien::RiceMath, share directories, FFI::CheckLib, system paths and the checkout's C<target/release>. A missing library throws C<Math::RiceMath::OptimSmall::Error::LibraryNotFound>.

=head1 EXPORTS

Nothing is exported by default. Select names from C<@EXPORT_OK>: C<use Math::RiceMath::OptimSmall qw(golden gradient_fd);>. Import names with C<_f32> for single precision.

=head1 FUNCTIONS

Arrays are array references. Matrices are stored row by row. C<n> is the parameter count. C<m> is the residual count. Allocate output and work arrays before the call. Array changes survive exceptions. An iteration limit leaves the best point in C<x>.

Scalar callbacks take a number. Objective callbacks with several inputs take an array reference. Both return a number. Residual and Jacobian callbacks take input and output array references. Fill every output element. Callback exceptions are rethrown unchanged. Non-finite trial values in searches count as positive infinity.

C<options> is a hash reference. Omit a trailing options argument, or pass C<undef>, for defaults. Tolerances must be finite and nonnegative. Limits must be positive. See L</NUMBER TYPES AND ACCURACY>. Error names below have the prefix C<Math::RiceMath::OptimSmall::Error::>. Every native call also has the loader and call faults in L</ERRORS>.

A minimum hash has C<x> (the updated caller array), C<value>, C<iterations>, C<evaluations>, C<jacobians> and C<stop>. A scalar minimum hash has C<x>, C<value>, C<lo>, C<hi>, C<iterations>, C<evaluations> and C<stop>. C<stop> is 0 for tolerance, 1 for gradient, 2 for a small step or 3 for no progress.

The examples below use C<$f> for the appropriate callback and preallocated arrays. Fitting examples use C<$r> for residuals and C<$j> for the Jacobian. For a one-parameter fit, use C<< my $r = sub { @{$_[1]} = ($_[0][0] - 1, 2 * ($_[0][0] - 1)); }; my $j = sub { @{$_[1]} = (1, 2); }; >>.

=head2 golden

C<golden(f, a, b, options)>. Finds a minimum of a curve with one valley. Use distinct finite limits. Returns a scalar minimum hash. Throws C<InvalidInput> for bad limits or options, C<NonFiniteValue> if both first values are non-finite, or C<IterationLimit> at a limit. Example: C<< my $v = golden(sub { ($_[0]-2)**2 }, 0, 5); >>.

=head2 golden_f32

Single precision form of L</golden>. Use C<golden_f32(f, a, b, options)>. Inputs, limits, return type and errors are the same. Example: C<< my $v = golden_f32(sub { ($_[0]-2)**2 }, 0, 5); >>.

=head2 bracket_min

C<bracket_min(f, a, b, options)>. Finds a valley interval from distinct finite start points. Returns a hash with C<a>, C<b>, C<c>, C<fa>, C<fb>, C<fc> and C<evaluations>. C<fb> is no greater than C<fa> and C<fc>. Throws C<InvalidInput> for bad starts or options, C<NonFiniteValue> for non-finite C<f(a)>, or C<IterationLimit> at a limit. Example: C<< my $v = bracket_min(sub { ($_[0]-2)**2 }, 0, 0.1); >>.

=head2 bracket_min_f32

Single precision form of L</bracket_min>. Use C<bracket_min_f32(f, a, b, options)>. Inputs, limits, return type and errors are the same. Example: C<< my $v = bracket_min_f32(sub { ($_[0]-2)**2 }, 0, 0.1); >>.

=head2 brent_min

C<brent_min(f, a, b, options)>. Finds a minimum with golden and parabolic steps. Inputs and return fields match L</golden>. Throws C<InvalidInput> for bad limits or options, C<NonFiniteValue> for a non-finite first value, or C<IterationLimit> at a limit. Example: C<< my $v = brent_min(sub { ($_[0]-1)**2 }, -3, 3); >>.

=head2 brent_min_f32

Single precision form of L</brent_min>. Use C<brent_min_f32(f, a, b, options)>. Inputs, limits, return type and errors are the same. Example: C<< my $v = brent_min_f32(sub { ($_[0]-1)**2 }, -3, 3); >>.

=head2 nelder_mead

C<nelder_mead(f, x, options, work)>. Uses a simplex to minimize a rough or noisy objective. C<x> must be nonempty and finite. Work needs C<nelder_mead_work_len(n)> elements. Returns a minimum hash. Throws C<InvalidInput> for bad inputs, options or short work, C<NonFiniteValue> at the start, or C<IterationLimit> at a limit. Example: C<< my $v = nelder_mead($f, \@x, undef, \@work); >>.

=head2 nelder_mead_f32

Single precision form of L</nelder_mead>. Use C<nelder_mead_f32(f, x, options, work)>. Inputs, limits, return type and errors are the same. Example: C<< my $v = nelder_mead_f32($f, \@x, undef, \@work); >>.

=head2 nelder_mead_bounded

C<nelder_mead_bounded(f, x, lower, upper, options, work)>. Bounds L</nelder_mead>. Each finite bound array must match C<x>. Each lower bound must be no greater than its upper bound. Start inside the box. Work length, return fields and errors match L</nelder_mead>. Invalid bounds or starts throw C<InvalidInput>. Example: C<< my $v = nelder_mead_bounded($f, \@x, \@lower, \@upper, undef, \@work); >>.

=head2 nelder_mead_bounded_f32

Single precision form of L</nelder_mead_bounded>. Use C<nelder_mead_bounded_f32(f, x, lower, upper, options, work)>. Inputs, limits, return type and errors are the same. Example: C<< my $v = nelder_mead_bounded_f32($f, \@x, \@lower, \@upper, undef, \@work); >>.

=head2 nelder_mead_work_len

C<nelder_mead_work_len(n)>. Returns the work element count for L</nelder_mead> and its bounded form. Use a whole parameter count C<n E<gt>= 1>. No numerical error is thrown. Example: C<< my $length = nelder_mead_work_len(2); >>.

=head2 nelder_mead_work_len_f32

Single precision form of L</nelder_mead_work_len>. Use C<nelder_mead_work_len_f32(n)>. Inputs, limits, return type and errors are the same. Example: C<< my $length = nelder_mead_work_len_f32(2); >>.

=head2 bfgs

C<bfgs(f, x, options, work)>. Minimizes a smooth objective with the BFGS method. The callback takes the point and an array reference for the gradient, fills the gradient and returns the value. Set C<gtol> in C<options>: the default is 0. Work needs C<bfgs_work_len(n)> elements. Returns a minimum hash. Throws C<InvalidInput> for an empty or non-finite C<x>, a short work array or bad options. Example: C<< my $v = bfgs(sub { $_[1][0] = 2 * $_[0][0]; $_[0][0]**2 }, \@x, { gtol => 1e-10 }, \@work); >>.

=head2 bfgs_f32

Single precision form of L</bfgs>. Inputs, limits, return type and errors are the same.

=head2 bfgs_work_len

C<bfgs_work_len(n)>. Returns the work element count for L</bfgs>. No numerical error is thrown.

=head2 bfgs_work_len_f32

Single precision form of L</bfgs_work_len>.

=head2 bfgs_fd

C<bfgs_fd(f, x, options, work)>. Minimizes a smooth objective with the BFGS method and a gradient from differences. The callback takes the point and returns the value. Work needs C<bfgs_fd_work_len(n)> elements. Returns a minimum hash. Throws C<InvalidInput> for an empty or non-finite C<x>, a short work array or bad options. Example: C<< my $v = bfgs_fd(sub { $_[0][0]**2 }, \@x, { gtol => 1e-6 }, \@work); >>.

=head2 bfgs_fd_f32

Single precision form of L</bfgs_fd>. Inputs, limits, return type and errors are the same.

=head2 bfgs_fd_work_len

C<bfgs_fd_work_len(n)>. Returns the work element count for L</bfgs_fd>. No numerical error is thrown.

=head2 bfgs_fd_work_len_f32

Single precision form of L</bfgs_fd_work_len>.

=head2 lbfgs

C<lbfgs(f, x, history, options, work)>. Minimizes a smooth objective with limited-memory BFGS and C<history> stored pairs. The callback is as for L</bfgs>. Work needs C<lbfgs_work_len(n, history)> elements. Returns a minimum hash. Throws C<InvalidInput> for bad input, a zero history or a short work array. Example: C<< my $v = lbfgs($f, \@x, 10, { gtol => 1e-10 }, \@work); >>.

=head2 lbfgs_f32

Single precision form of L</lbfgs>. Inputs, limits, return type and errors are the same.

=head2 lbfgs_work_len

C<lbfgs_work_len(n, history)>. Returns the work element count for L</lbfgs>. No numerical error is thrown.

=head2 lbfgs_work_len_f32

Single precision form of L</lbfgs_work_len>.

=head2 powell

C<powell(f, x, options, work)>. Uses direction searches to minimize a smooth objective. C<x> must be nonempty and finite. Work needs C<powell_work_len(n)> elements. Returns a minimum hash. Throws C<InvalidInput> for bad inputs, options or short work, C<NonFiniteValue> at the start, or C<IterationLimit> at a limit. Example: C<< my $v = powell($f, \@x, undef, \@work); >>.

=head2 powell_f32

Single precision form of L</powell>. Use C<powell_f32(f, x, options, work)>. Inputs, limits, return type and errors are the same. Example: C<< my $v = powell_f32($f, \@x, undef, \@work); >>.

=head2 powell_bounded

C<powell_bounded(f, x, lower, upper, options, work)>. Bounds L</powell>. Each finite bound array must match C<x>. Each lower bound must be no greater than its upper bound. Start inside the box. Work length, return fields and errors match L</powell>. Invalid bounds or starts throw C<InvalidInput>. Example: C<< my $v = powell_bounded($f, \@x, \@lower, \@upper, undef, \@work); >>.

=head2 powell_bounded_f32

Single precision form of L</powell_bounded>. Use C<powell_bounded_f32(f, x, lower, upper, options, work)>. Inputs, limits, return type and errors are the same. Example: C<< my $v = powell_bounded_f32($f, \@x, \@lower, \@upper, undef, \@work); >>.

=head2 powell_work_len

C<powell_work_len(n)>. Returns the work element count for L</powell> and its bounded form. Use a whole parameter count C<n E<gt>= 1>. No numerical error is thrown. Example: C<< my $length = powell_work_len(2); >>.

=head2 powell_work_len_f32

Single precision form of L</powell_work_len>. Use C<powell_work_len_f32(n)>. Inputs, limits, return type and errors are the same. Example: C<< my $length = powell_work_len_f32(2); >>.

=head2 levenberg_marquardt

C<levenberg_marquardt(residual, jacobian, x, m, options, work)>. Fits residuals with a caller Jacobian. Use nonempty finite C<x>, C<m E<gt>= n>, C<m> residual outputs and C<m*n> Jacobian outputs. Work needs C<lm_work_len(m,n)> elements. Returns a minimum hash. Throws C<InvalidInput> for bad dimensions, options or short arrays, C<NonFiniteValue> for first residuals, C<IterationLimit> at a limit, or C<NotPositiveDefinite> if the solve fails. Example: C<< my $v = levenberg_marquardt($r, $j, \@x, 2, undef, \@work); >>.

=head2 levenberg_marquardt_f32

Single precision form of L</levenberg_marquardt>. Use C<levenberg_marquardt_f32(residual, jacobian, x, m, options, work)>. Inputs, limits, return type and errors are the same. Example: C<< my $v = levenberg_marquardt_f32($r, $j, \@x, 2, undef, \@work); >>.

=head2 levenberg_marquardt_fd

C<levenberg_marquardt_fd(residual, x, m, options, work)>. Fits residuals with a forward-difference Jacobian. Dimensions, work, return fields and errors match L</levenberg_marquardt>. No Jacobian callback is needed. A non-finite residual throws C<NonFiniteValue>. Residuals must be defined at nearby trial points. Example: C<< my $v = levenberg_marquardt_fd($r, \@x, 2, undef, \@work); >>.

=head2 levenberg_marquardt_fd_f32

Single precision form of L</levenberg_marquardt_fd>. Use C<levenberg_marquardt_fd_f32(residual, x, m, options, work)>. Inputs, limits, return type and errors are the same. Example: C<< my $v = levenberg_marquardt_fd_f32($r, \@x, 2, undef, \@work); >>.

=head2 levenberg_marquardt_weighted

C<levenberg_marquardt_weighted(residual, jacobian, weights, x, m, options, work)>. Fits with one weight per residual. Weights must be finite and positive. Dimensions, work, return fields and other errors match L</levenberg_marquardt>. Invalid weights throw C<InvalidInput>. Larger weights give observations more effect. Example: C<< my $v = levenberg_marquardt_weighted($r, $j, [1,2], \@x, 2, undef, \@work); >>.

=head2 levenberg_marquardt_weighted_f32

Single precision form of L</levenberg_marquardt_weighted>. Use C<levenberg_marquardt_weighted_f32(residual, jacobian, weights, x, m, options, work)>. Inputs, limits, return type and errors are the same. Example: C<< my $v = levenberg_marquardt_weighted_f32($r, $j, [1,2], \@x, 2, undef, \@work); >>.

=head2 levenberg_marquardt_robust

C<levenberg_marquardt_robust(residual, jacobian, loss, f_scale, x, m, options, work)>. Reduces the effect of outliers. C<loss> is 0 (linear), 1 (soft L1), 2 (Huber), 3 (Cauchy) or 4 (arctan). C<f_scale> must be finite and positive. Work needs C<lm_robust_work_len(m,n)> elements. Other dimensions, return fields and errors match L</levenberg_marquardt>. Invalid loss or scale throws C<InvalidInput>. Example: C<< my $v = levenberg_marquardt_robust($r, $j, 2, 1, \@x, 2, undef, \@work); >>.

=head2 levenberg_marquardt_robust_f32

Single precision form of L</levenberg_marquardt_robust>. Use C<levenberg_marquardt_robust_f32(residual, jacobian, loss, f_scale, x, m, options, work)>. Inputs, limits, return type and errors are the same. Example: C<< my $v = levenberg_marquardt_robust_f32($r, $j, 2, 1, \@x, 2, undef, \@work); >>.

=head2 lm_work_len

C<lm_work_len(m, n)>. Returns a work element count for plain, weighted and finite-difference fits. Use whole counts C<n E<gt>= 1> and C<m E<gt>= n>. No numerical error is thrown. Example: C<< my $length = lm_work_len(4, 2); >>.

=head2 lm_work_len_f32

Single precision form of L</lm_work_len>. Use C<lm_work_len_f32(m, n)>. Inputs, limits, return type and errors are the same. Example: C<< my $length = lm_work_len_f32(4, 2); >>.

=head2 lm_robust_work_len

C<lm_robust_work_len(m, n)>. Returns a work element count for robust fits. Use whole counts C<n E<gt>= 1> and C<m E<gt>= n>. No numerical error is thrown. Example: C<< my $length = lm_robust_work_len(4, 2); >>.

=head2 lm_robust_work_len_f32

Single precision form of L</lm_robust_work_len>. Use C<lm_robust_work_len_f32(m, n)>. Inputs, limits, return type and errors are the same. Example: C<< my $length = lm_robust_work_len_f32(4, 2); >>.

=head2 covariance

C<covariance(jac, m, n, cost, cov, work)>. Calculates fitted parameter uncertainty. Use C<n E<gt>= 1>, C<m E<gt> n>, C<m*n> Jacobian elements, C<n*n> output elements and C<n*n+n> work elements. Cost is half the residual sum of squares. It must be finite and nonnegative. Returns C<undef> with covariance in C<cov>. Throws C<InvalidInput> for bad dimensions, cost or short arrays, or C<NotPositiveDefinite> for a singular Jacobian. Example: C<< covariance(\@jac, 4, 2, 0.1, \@cov, \@work); >>.

=head2 covariance_f32

Single precision form of L</covariance>. Use C<covariance_f32(jac, m, n, cost, cov, work)>. Inputs, limits, return type and errors are the same. Example: C<< covariance_f32(\@jac, 4, 2, 0.1, \@cov, \@work); >>.

=head2 covariance_unscaled

C<covariance_unscaled(jac, m, n, cov, work)>. Calculates covariance without residual scaling. Dimensions, output, work and errors match L</covariance>. No cost argument is needed. Returns C<undef> with the matrix in C<cov>. Example: C<< covariance_unscaled(\@jac, 4, 2, \@cov, \@work); >>.

=head2 covariance_unscaled_f32

Single precision form of L</covariance_unscaled>. Use C<covariance_unscaled_f32(jac, m, n, cov, work)>. Inputs, limits, return type and errors are the same. Example: C<< covariance_unscaled_f32(\@jac, 4, 2, \@cov, \@work); >>.

=head2 nnls

C<nnls(a, m, n, b, x, work)>. Finds the best fit of C<a x = b> with every unknown at least 0. C<a> is a flat row-major array of C<m> rows and C<n> columns; C<n> is 1 to 64. C<x> gets C<n> numbers. C<work> needs C<nnls_work_len(m, n)> places and holds the dual vector in its first C<n> places afterwards. Returns a hash with C<residual_norm>, C<iterations> and C<free_count>. Throws C<InvalidInput> for bad sizes or values. Example: C<< my $r = nnls(\@a, 2, 2, \@b, \@x, \@work); >>.

=head2 nnls_f32

Single precision form of L</nnls>. Use C<nnls_f32(a, m, n, b, x, work)>. Inputs, limits, return type and errors are the same.

=head2 nnls_weighted

C<nnls_weighted(a, m, n, b, sigma, x, work)>. The same as L</nnls>, with the error C<sigma> of each of the C<m> rows (each above 0). Returns the same hash. Example: C<< my $r = nnls_weighted(\@a, 3, 2, \@b, \@sigma, \@x, \@work); >>.

=head2 nnls_weighted_f32

Single precision form of L</nnls_weighted>. Use C<nnls_weighted_f32(a, m, n, b, sigma, x, work)>. Inputs, limits, return type and errors are the same.

=head2 bounded_least_squares

C<bounded_least_squares(a, m, n, b, lower, upper, x, work)>. Finds the best fit with each unknown between C<lower> and C<upper> (C<n> numbers each; a bound may be infinite). Returns the same hash as L</nnls>. Example: C<< my $r = bounded_least_squares(\@a, 2, 1, \@b, \@lo, \@hi, \@x, \@work); >>.

=head2 bounded_least_squares_f32

Single precision form of L</bounded_least_squares>. Use C<bounded_least_squares_f32(a, m, n, b, lower, upper, x, work)>. Inputs, limits, return type and errors are the same.

=head2 nnls_covariance

C<nnls_covariance(a, m, n, x, residual_norm, cov, work)>. Calculates the C<n> by C<n> covariance of the free unknowns of an L</nnls> fit; an unknown at 0 gets zeros. C<cov> needs C<n*n> places and C<work> needs C<2*n*n>. Returns C<undef>. Throws C<InvalidInput> for bad sizes or dependent free columns. Example: C<< nnls_covariance(\@a, 3, 2, \@x, 2.0, \@cov, \@work); >>.

=head2 nnls_covariance_f32

Single precision form of L</nnls_covariance>. Use C<nnls_covariance_f32(a, m, n, x, residual_norm, cov, work)>. Inputs, limits, return type and errors are the same.

=head2 nnls_with_sum_constraint

C<nnls_with_sum_constraint(a, m, n, b, total, x, work)>. The same as L</nnls>, with the sum of the unknowns held at C<total>. C<work> needs C<nnls_work_len(m + 1, n)> places. Returns the same hash. Example: C<< my $r = nnls_with_sum_constraint(\@a, 3, 2, \@b, 1.0, \@x, \@work); >>.

=head2 nnls_with_sum_constraint_f32

Single precision form of L</nnls_with_sum_constraint>. Use C<nnls_with_sum_constraint_f32(a, m, n, b, total, x, work)>. Inputs, limits, return type and errors are the same.

=head2 nnls_work_len

C<nnls_work_len(m, n)>. Returns the work length that the C library needs for C<m> rows and C<n> unknowns: C<m*n + 2*m + 4*n>. No single precision form is needed; the length counts places. Example: C<< my $len = nnls_work_len(3, 2); >>.

=head2 nnls_work_len_f32

Single precision form of L</nnls_work_len>. Use C<nnls_work_len_f32(m, n)>. The result is the same. Example: C<< my $len = nnls_work_len_f32(3, 2); >>.

=head2 standard_errors

C<standard_errors(cov, n, se)>. Calculates error bars from covariance. Use C<n E<gt>= 1>, C<n*n> covariance elements and C<n> output places. Returns C<undef> with errors in C<se>. Throws C<InvalidInput> for zero dimension or short arrays. Example: C<< standard_errors(\@cov, 2, \@se); >>.

=head2 standard_errors_f32

Single precision form of L</standard_errors>. Use C<standard_errors_f32(cov, n, se)>. Inputs, limits, return type and errors are the same. Example: C<< standard_errors_f32(\@cov, 2, \@se); >>.

=head2 correlation

C<correlation(cov, n, corr)>. Calculates correlations from covariance. Use C<n E<gt>= 1> and C<n*n> input and output elements. Covariance diagonal values must be positive. Returns C<undef> with correlations in C<corr>. Throws C<InvalidInput> for zero dimension, short arrays or a nonpositive diagonal. Example: C<< correlation(\@cov, 2, \@corr); >>.

=head2 correlation_f32

Single precision form of L</correlation>. Use C<correlation_f32(cov, n, corr)>. Inputs, limits, return type and errors are the same. Example: C<< correlation_f32(\@cov, 2, \@corr); >>.

=head2 gradient_fd

C<gradient_fd(f, x, g)>. Calculates central-difference slopes. Use nonempty finite C<x> and at least C<n> output places in C<g>. Restores C<x>. Returns an evaluation count. Throws C<InvalidInput> for bad inputs or short output, or C<NonFiniteValue> for a non-finite objective value. Example: C<< my $count = gradient_fd($f, \@x, \@g); >>.

=head2 gradient_fd_f32

Single precision form of L</gradient_fd>. Use C<gradient_fd_f32(f, x, g)>. Inputs, limits, return type and errors are the same. Example: C<< my $count = gradient_fd_f32($f, \@x, \@g); >>.

=head2 gradient_richardson

C<gradient_richardson(f, x, g)>. Calculates slopes with Richardson extrapolation. It uses more evaluations to reduce error. Inputs, outputs, evaluation-count return and errors match L</gradient_fd>. Example: C<< my $count = gradient_richardson($f, \@x, \@g); >>.

=head2 gradient_richardson_f32

Single precision form of L</gradient_richardson>. Use C<gradient_richardson_f32(f, x, g)>. Inputs, limits, return type and errors are the same. Example: C<< my $count = gradient_richardson_f32($f, \@x, \@g); >>.

=head2 derivative_richardson

C<derivative_richardson(f, x)>. Calculates a scalar slope with Richardson extrapolation. Use finite C<x>. Returns a hash with C<value> and C<evaluations>. Throws C<InvalidInput> for non-finite C<x>, or C<NonFiniteValue> for non-finite callback values. Example: C<< my $v = derivative_richardson(sub { $_[0]**3 }, 2); >>.

=head2 derivative_richardson_f32

Single precision form of L</derivative_richardson>. Use C<derivative_richardson_f32(f, x)>. Inputs, limits, return type and errors are the same. Example: C<< my $v = derivative_richardson_f32(sub { $_[0]**3 }, 2); >>.

=head2 jacobian_fd

C<jacobian_fd(f, x, r0, jac, work)>. Calculates a forward-difference Jacobian. Use nonempty finite C<x>, nonempty C<r0> containing the C<m> callback results at C<x>, C<m*n> Jacobian places and C<m> work places. Restores C<x>. Returns an evaluation count. Throws C<InvalidInput> for bad inputs or short arrays, or C<NonFiniteValue> for non-finite callback results. Example: C<< my $count = jacobian_fd($r, \@x, \@r0, \@jac, \@work); >>.

=head2 jacobian_fd_f32

Single precision form of L</jacobian_fd>. Use C<jacobian_fd_f32(f, x, r0, jac, work)>. Inputs, limits, return type and errors are the same. Example: C<< my $count = jacobian_fd_f32($r, \@x, \@r0, \@jac, \@work); >>.

=head2 hessian_fd

C<hessian_fd(f, x, hess)>. Calculates second slopes. Inputs and errors match L</gradient_fd>, except the output needs C<n*n> places. Restores C<x>. Returns an evaluation count with the Hessian in C<hess>. Example: C<< my $count = hessian_fd($f, \@x, \@hess); >>.

=head2 hessian_fd_f32

Single precision form of L</hessian_fd>. Use C<hessian_fd_f32(f, x, hess)>. Inputs, limits, return type and errors are the same. Example: C<< my $count = hessian_fd_f32($f, \@x, \@hess); >>.

=head2 cholesky_factor

C<cholesky_factor(a, n)>. Factors a symmetric positive definite matrix. Use C<n E<gt>= 1> and C<n*n> elements. Only the lower triangle is read and replaced. Returns C<undef>. Throws C<InvalidInput> for zero dimension or short storage, or C<NotPositiveDefinite> for an invalid pivot. Earlier columns can change before failure. Example: C<< my @a = (4,2,2,3); cholesky_factor(\@a, 2); >>.

=head2 cholesky_factor_f32

Single precision form of L</cholesky_factor>. Use C<cholesky_factor_f32(a, n)>. Inputs, limits, return type and errors are the same. Example: C<< my @a = (4,2,2,3); cholesky_factor_f32(\@a, 2); >>.

=head2 cholesky_solve

C<cholesky_solve(l, n, b)>. Solves equations with the factor from L</cholesky_factor>. Use C<n E<gt>= 1>, C<n*n> factor elements and C<n> right-hand-side elements. Returns C<undef> with the solution replacing C<b>. Throws C<InvalidInput> for zero dimension or short arrays. It does not validate the factor. Example: C<< cholesky_solve(\@a, 2, \@b); >>.

=head2 cholesky_solve_f32

Single precision form of L</cholesky_solve>. Use C<cholesky_solve_f32(l, n, b)>. Inputs, limits, return type and errors are the same. Example: C<< cholesky_solve_f32(\@a, 2, \@b); >>.

=head2 cholesky_logdet

C<cholesky_logdet(l, n)>. Returns the natural logarithm of the original matrix determinant. Use the factor from L</cholesky_factor>, C<n E<gt>= 1> and C<n*n> elements. Throws C<InvalidInput> for zero dimension or short storage. Example: C<< my $value = cholesky_logdet(\@a, 2); >>.

=head2 cholesky_logdet_f32

Single precision form of L</cholesky_logdet>. Use C<cholesky_logdet_f32(l, n)>. Inputs, limits, return type and errors are the same. Example: C<< my $value = cholesky_logdet_f32(\@a, 2); >>.

=head2 cholesky_inverse

C<cholesky_inverse(l, n, out)>. Calculates the inverse from a Cholesky factor. Use C<n E<gt>= 1> and C<n*n> factor and output elements. Returns C<undef> with the inverse in C<out>. Throws C<InvalidInput> for zero dimension or short arrays. Prefer L</cholesky_solve> for equations. Example: C<< cholesky_inverse(\@a, 2, \@out); >>.

=head2 cholesky_inverse_f32

Single precision form of L</cholesky_inverse>. Use C<cholesky_inverse_f32(l, n, out)>. Inputs, limits, return type and errors are the same. Example: C<< cholesky_inverse_f32(\@a, 2, \@out); >>.

=head2 cholesky_rank1_update

C<cholesky_rank1_update(l, n, v)>. Updates a Cholesky factor for the matrix plus C<v*v^T>. Use C<n E<gt>= 1>, C<n*n> factor elements and C<n> vector elements. Returns C<undef> with the updated factor in C<l>. Throws C<InvalidInput> for zero dimension or short arrays, or C<NotPositiveDefinite> if the update fails. Example: C<< cholesky_rank1_update(\@a, 2, [1,0]); >>.

=head2 cholesky_rank1_update_f32

Single precision form of L</cholesky_rank1_update>. Use C<cholesky_rank1_update_f32(l, n, v)>. Inputs, limits, return type and errors are the same. Example: C<< cholesky_rank1_update_f32(\@a, 2, [1,0]); >>.

=head2 Calibration curves

The curve is a number: 0 for the four parameter logistic curve (parameters C<a b ln_c d>: response at zero, slope, natural logarithm of the mid point and response at infinity), 1 for the five parameter logistic curve (the same four and an asymmetry C<g> at the end) and 2 for the Michaelis-Menten curve (C<vmax ln_km>). Every function has an C<_f32> form for single precision. A wrong curve number, a wrong array length or a response outside the curve range raises an error object, as the other functions do.

=head2 curve_work_len

C<curve_work_len(curve, m)>. Returns the work array length that C<curve_fit> and C<curve_covariance> need for C<m> readings. Example: C<< my $n = curve_work_len( 0, 8 ); >>.

=head2 curve_work_len_f32

Single precision form of L</curve_work_len>. Example: C<< my $n = curve_work_len_f32( 0, 8 ); >>.

=head2 curve_value

C<curve_value(curve, p, x)>. Returns the response of the curve at the concentration C<x>. Example: C<< my $y = curve_value( 0, [ 0.05, 1.3, 0.9, 3.2 ], 1.5 ); >>.

=head2 curve_value_f32

Single precision form of L</curve_value>. Example: C<< my $y = curve_value_f32( 0, [ 0.05, 1.3, 0.9, 3.2 ], 1.5 ); >>.

=head2 curve_gradient

C<curve_gradient(curve, p, x, grad)>. Returns the response at C<x> and writes its derivatives with respect to each parameter into C<grad>, which has one place for each parameter. Example: C<< my @g = (0) x 4; my $y = curve_gradient( 0, \@p, 1.5, \@g ); >>.

=head2 curve_gradient_f32

Single precision form of L</curve_gradient>. Example: C<< my $y = curve_gradient_f32( 0, \@p, 1.5, \@g ); >>.

=head2 curve_start

C<curve_start(curve, x, y, p)>. Writes a start guess for the parameters, taken from the readings C<x> and C<y>, into C<p>. Example: C<< curve_start( 0, \@x, \@y, \@p ); >>.

=head2 curve_start_f32

Single precision form of L</curve_start>. Example: C<< curve_start_f32( 0, \@x, \@y, \@p ); >>.

=head2 curve_fit

C<curve_fit(curve, x, y, weights, p, options, work)>. Fits the curve to the readings. C<p> holds the start guess and receives the fit. C<weights> may be an empty array for equal weights. C<options> is C<undef> or a hash as for L</nelder_mead>. C<work> has C<curve_work_len> places. Returns a hash with C<value> (the cost), C<iterations>, C<evaluations>, C<jacobians>, C<stop> and C<p>. Example: C<< my $fit = curve_fit( 0, \@x, \@y, [], \@p, undef, \@work ); >>.

=head2 curve_fit_f32

Single precision form of L</curve_fit>. Example: C<< my $fit = curve_fit_f32( 0, \@x, \@y, [], \@p, undef, \@work ); >>.

=head2 curve_covariance

C<curve_covariance(curve, x, weights, p, cost, cov, work)>. Writes the covariance matrix of the fitted parameters, row by row, into C<cov> (C<k*k> places for C<k> parameters). C<cost> is the C<value> that C<curve_fit> returned. Example: C<< curve_covariance( 0, \@x, [], \@p, $fit->{value}, \@cov, \@work ); >>.

=head2 curve_covariance_f32

Single precision form of L</curve_covariance>. Example: C<< curve_covariance_f32( 0, \@x, [], \@p, $cost, \@cov, \@work ); >>.

=head2 curve_value_u

C<curve_value_u(curve, p, cov, x)>. Returns an array reference with the response at C<x> and its standard uncertainty. Example: C<< my ( $y, $sd ) = @{ curve_value_u( 0, \@p, \@cov, 1.5 ) }; >>.

=head2 curve_value_u_f32

Single precision form of L</curve_value_u>. Example: C<< my ( $y, $sd ) = @{ curve_value_u_f32( 0, \@p, \@cov, 1.5 ) }; >>.

=head2 curve_inverse

C<curve_inverse(curve, p, y)>. Returns the concentration that gives the response C<y>. The response must lie inside the range of the curve. Example: C<< my $x = curve_inverse( 0, \@p, 2.0 ); >>.

=head2 curve_inverse_f32

Single precision form of L</curve_inverse>. Example: C<< my $x = curve_inverse_f32( 0, \@p, 2.0 ); >>.

=head2 curve_inverse_u

C<curve_inverse_u(curve, p, cov, y, sigma_y)>. Returns an array reference with the concentration for the response C<y> and its standard uncertainty, from the fit covariance and the uncertainty C<sigma_y> of the reading. Example: C<< my ( $x, $sd ) = @{ curve_inverse_u( 0, \@p, \@cov, 2.0, 0.05 ) }; >>.

=head2 curve_inverse_u_f32

Single precision form of L</curve_inverse_u>. Example: C<< my ( $x, $sd ) = @{ curve_inverse_u_f32( 0, \@p, \@cov, 2.0, 0.05 ) }; >>.

=head2 curve_half_response

C<curve_half_response(curve, p)>. Returns the concentration at half of the response range (the C<EC50> or C<Km>). Example: C<< my $c = curve_half_response( 0, \@p ); >>.

=head2 curve_half_response_f32

Single precision form of L</curve_half_response>. Example: C<< my $c = curve_half_response_f32( 0, \@p ); >>.

=head2 curve_half_response_u

C<curve_half_response_u(curve, p, cov)>. Returns an array reference with the half response concentration and its standard uncertainty. Example: C<< my ( $c, $sd ) = @{ curve_half_response_u( 0, \@p, \@cov ) }; >>.

=head2 curve_half_response_u_f32

Single precision form of L</curve_half_response_u>. Example: C<< my ( $c, $sd ) = @{ curve_half_response_u_f32( 0, \@p, \@cov ) }; >>.

=head2 odr_fit

    odr_fit( $model, $deriv, $n, $m, $q, $x, $y, $sigma_x, $sigma_y, $beta, $delta, $cov, $options, $work );

Fit an explicit model with errors in x and y. The model receives x, beta and an output array of q values. The derivative receives x, beta, g and xd; fill g (q by p) and xd (q by m) row by row.

=head2 odr_fit_cov

    odr_fit_cov( $model, $deriv, $n, $m, $q, $x, $y, $err_cov, $beta, $delta, $cov, $options, $work );

Fit with a full error covariance for each point. Each matrix has side m + q, with x entries before y entries, stored row by row.

=head2 odr_fit_fd

    odr_fit_fd( $model, $n, $m, $q, $x, $y, $sigma_x, $sigma_y, $beta, $delta, $cov, $options, $work );

Fit an explicit model using finite differences instead of a derivative callback.

=head2 odr_fit_implicit

    odr_fit_implicit( $model, $deriv, $n, $m, $q, $x, $y, $sigma_x, $sigma_y, $beta, $delta, $cov, $options, $work );

Fit a scalar implicit equation. The model writes one value that is zero on the curve. Use q = 1 and empty y and sigma_y arrays; m is the number of coordinates per point.

=head2 odr_fixed

    odr_fixed( $model, $deriv, $n, $m, $q, $x, $y, $sigma_x, $sigma_y, $fixed, $lower, $upper, $beta, $delta, $cov, $options, $work );

Fit an explicit model with fixed parameters and bounds. The fixed array has byte flags (0 free, 1 fixed). Each limits array may be empty, or have one element per parameter.

=head2 odr_fit_model

    odr_fit_model( $model_id, $n, $x, $y, $sigma_x, $sigma_y, $beta, $delta, $cov, $options, $work );

Fit a built-in model: 0 line, 1 polynomial, 2 exponential, 3 power, 4 implicit circle. For a circle, x has two coordinates per point and y and sigma_y are empty.

=head2 odr_work_len

    odr_work_len( $n, $p, $m, $q );

Return the required work-array length for n points, p parameters, m input coordinates and q responses. Overflow returns the C size sentinel. Input validation takes place in the fit functions. This helper has no precision suffix.

The ODR entry points use double precision. Pass array references for data,
outputs and work. C<beta> is the start value and receives the fitted parameters;
C<delta> has n * m entries and C<cov> has p * p entries. All fit functions return
a hash with those three caller arrays, C<s>, C<scale>, C<dof>, C<iterations>,
C<evaluations> and C<stop>. Options occupy a required argument position; pass
C<undef> for defaults. Callback exceptions are rethrown after the native call.
An iteration limit throws the usual error and leaves the best parameters in
C<beta>. Other input errors use the native argument details.

=head1 ERRORS

Nonzero C status throws a blessed hash derived from L<Math::RiceMath::OptimSmall::Error>. Classes have the prefix C<Math::RiceMath::OptimSmall::Error::>:

C<InvalidInput>: an argument or option is invalid. C<NonFiniteValue>: a required objective or residual value is not finite. C<IterationLimit>: a search reached its iteration or evaluation limit. Array changes remain available. The exception has no best-result accessor.

C<NotPositiveDefinite>: a matrix pivot failed. C<index> identifies the column when present. C<NullPointer>, C<Panic> and C<UnknownError>: a null C pointer, caught Rust panic or unknown status kind. Report these call faults as issues. C<LibraryNotFound>: the loader found no shared library. Its message gives paths and installation hints. C<Ok> exists for status kind 0. Successful public calls do not throw it.

Methods read fields: C<status> is the full C status, C<kind> its low byte, and C<kind_name> a name such as C<invalid_input>. C<field> and C<reason> identify the core input and reason. C<position> is the zero-based C argument position when encoded. C<expected>, C<found> and C<index> are integer details. C<expected_value> and C<found_value> are floating details. Absent details return C<undef>. String conversion gives the message. C<LibraryNotFound> has only a message; its detail methods return C<undef>.

Catch errors with C<eval> and test C<< $@->isa('Math::RiceMath::OptimSmall::Error::InvalidInput') >> before reading methods. Callback exceptions pass through unchanged.

=head1 NUMBER TYPES AND ACCURACY

All numerical values are Perl numbers. Default functions pass C<double>. The C<_f32> forms pass C<float> and round numerical inputs and outputs to single precision. Work-length forms return the same integer count in both precisions. There is no exact-integer, decimal-string or arbitrary-precision numerical interface. Ordinary Perl numeric conversion applies. Counts and dimensions must be whole numbers. Arrays are copied to C storage and back.

Options are a hash reference. Omitted fields keep C defaults. C<xtol_abs> and C<xtol_rel> default to the square root of machine epsilon. C<ftol_abs> and C<ftol_rel> default to machine epsilon. C<gtol> defaults to 0. C<max_iter> defaults to 10000. C<max_evals> defaults to 100000. Absolute tolerances have the quantity's units. Relative tolerances have no unit. Machine epsilon is C<2^-52> for double and C<2^-23> for single precision.

Results come from the compiled Rust core. No second numerical implementation is used. Rust validation uses independent 70-digit references. Perl replay tests compare stored Rust results in both precisions, including successful result bits. For 14 iteration-limit rows they compare status and field under the documented replay waiver. Accuracy depends on method, tolerances, scale and conditioning. No universal decimal-digit guarantee is made. See the user page for function bounds.

=head1 SEE ALSO

L<Math::RiceMath::OptimSmall::Error>, L<Math::RiceMath::OptimSmall::FFI>, L<Math::RiceMath>, L<https://github.com/ricemath/ricemath-optim-small/blob/HEAD/docs/perl.md>, L<https://ricemath.com/>.

=head1 SUPPORT

Report faults at L<https://github.com/ricemath/ricemath-optim-small/issues>. Module page: L<https://metacpan.org/pod/Math::RiceMath::OptimSmall>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice. Licensed under MIT OR Apache-2.0. L<https://justanyone.com> is the author's home page.

=cut
