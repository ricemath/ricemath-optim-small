package Math::RiceMath::OptimSmall;
use 5.020;
use strict;
use warnings;
use Exporter qw(import);
use Symbol   qw(qualify_to_ref);
use Math::RiceMath::OptimSmall::FFI;
our $VERSION = 'v0.1.1';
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
levenberg_marquardt|residual jacobian x m options work|3:residual 3:jacobian ctx +x #x m options +work #work res|Minimum
levenberg_marquardt_weighted|residual jacobian weights x m options work|3:residual 3:jacobian ctx +weights #weights +x #x m options +work #work res|Minimum
levenberg_marquardt_fd|residual x m options work|3:residual ctx +x #x m options +work #work res|Minimum
levenberg_marquardt_robust|residual jacobian loss f_scale x m options work|3:residual 3:jacobian ctx loss f_scale +x #x m options +work #work res|Minimum
nelder_mead|f x options work|2 ctx +x #x options +work #work res|Minimum
nelder_mead_bounded|f x lower upper options work|2 ctx +x #x +lower #lower +upper #upper options +work #work res|Minimum
powell|f x options work|2 ctx +x #x options +work #work res|Minimum
powell_bounded|f x lower upper options work|2 ctx +x #x +lower #lower +upper #upper options +work #work res|Minimum
TABLE

for my $row (@table) {
    for my $single ( 0, 1 ) {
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

This module finds minima of functions and fits nonlinear least-squares models. It also calculates derivatives, covariance tables and Cholesky matrix operations. It calls the verified Rust core through the C shared library C<ricemath-optim-small-capi>. C<FFI::Platypus> connects Perl to that library. There is no second numerical implementation.

=head1 INSTALLATION

Use Perl 5.20 or newer and C<FFI::Platypus> 2.00 or newer.
Install a prebuilt C<ricemath-optim-small-capi> shared library from
L<https://github.com/ricemath/ricemath-optim-small/releases>.
Put it in a system library directory. Or set C<RICEMATH_OPTIMSMALL_LIB> to its full path.
Then install the Perl distribution:

    cpanm Math::RiceMath::OptimSmall

C<RICEMATH_OPTIM_SMALL_LIB> is also accepted. C<RICEMATH_OPTIMSMALL_LIB> takes priority.
The loader also checks optional Alien::RiceMath, distribution share directories,
FFI::CheckLib, system paths and the checkout's C<target/release> directory.
A missing library throws C<Math::RiceMath::OptimSmall::Error::LibraryNotFound>.

=head1 EXPORTS

Nothing is exported by default. Select names from C<@EXPORT_OK>:

    use Math::RiceMath::OptimSmall qw(golden gradient_fd);

Every function below has a C<_f32> form. Import that name to use single precision.

=head1 FUNCTIONS

Arrays are array references. Matrices are stored row by row. C<n> is the number of inputs. C<m> is the number of residuals. Allocate all output and work arrays before the call. Array changes survive an exception. An iteration limit leaves the best point in C<x>.

Scalar callbacks take a number and return a number.
Objective callbacks with several inputs take an input array reference and return a number.
Residual and Jacobian callbacks take input and output array references.
Fill every output element. A Jacobian has C<m*n> elements, stored row by row.
Callback exceptions are thrown again unchanged after the native call returns.

C<options> is an optional hash reference. Omit it, or pass C<undef>, for the defaults.
Tolerances must be finite and nonnegative. Iteration and evaluation limits must be positive.
See L</NUMBER TYPES AND ACCURACY> for keys and defaults.
C<stop> is 0 for tolerance, 1 for gradient, 2 for a small step and 3 for no progress.

Function error names below have the prefix C<Math::RiceMath::OptimSmall::Error::>.
Every native call also needs the shared library. See L</ERRORS> for loader and call faults.
Work-length functions return counts of elements, not bytes.
Use C<nelder_mead_work_len> or C<powell_work_len> for their bounded forms too.
Use C<lm_work_len> for plain, weighted and finite-difference fits.
Use C<lm_robust_work_len> for robust fits.
Covariance needs C<n*n+n> work elements. C<jacobian_fd> needs C<m> work elements.

The fitting examples below share these callbacks. They fit one parameter to two observations:

    my $residual = sub { $_[1][0] = $_[0][0] - 1; $_[1][1] = 2 * ($_[0][0] - 1); };
    my $jacobian = sub { @{$_[1]} = (1, 2); };

=head2 golden

Finds the lowest point of a curve with one valley, between two known limits. Use it when your curve is rough and you want a safe search. B<Call:> C<golden(f, a, b, options)>.
B<Inputs:> C<f>: Your rule. It takes one number and gives one number. Gives a number for each input. C<a>: First start point or limit. Finite. Must differ from C<b>. C<b>: Second start point or limit. Finite. Must differ from C<a>. C<options>: Search settings. C<undef> selects the defaults. Each tolerance finite and at least 0. C<max_iter> and C<max_evals> at least 1.
B<Returns:> Hash ref: C<x> (best input), C<value> (its value), C<lo>, C<hi> (the last interval), C<iterations>, C<evaluations> (counts) and C<stop> (the reason, a number: 0 tolerance, 1 gradient, 2 small step, 3 no progress).
B<Errors:> C<InvalidInput>: C<a> or C<b> is not finite, C<a> equals C<b>, or an option is not valid. Give two different finite limits and valid options. C<NonFiniteValue>: Both first values are not finite numbers. Start where the rule is defined. C<IterationLimit>: The search reached C<max_iter> or C<max_evals>. Raise the limit, or loosen a tolerance.

    my $f = sub { ( $_[0] - 2 )**2 };
    my $r = golden( $f, 0, 5 );
    printf "x = %.4f, stop = %d\n", $r->{x}, $r->{stop};

=head2 golden_f32

Single precision form of L</golden>. Use C<golden_f32(f, a, b, options)> with the same inputs, limits, outputs and errors. Example, with the setup above: C<< my $r = golden_f32( $f, 0, 5 ); >>. Values are rounded to C<float>.

=head2 bracket_min

Finds an interval that surely holds a valley, when you only know two start points. Use it before C<golden> or C<brent_min> when you do not know where to search. B<Call:> C<bracket_min(f, a, b, options)>.
B<Inputs:> C<f>: Your rule. It takes one number and gives one number. Gives a number for each input. C<a>: First start point or limit. Finite. Must differ from C<b>. C<b>: Second start point or limit. Finite. Must differ from C<a>. C<options>: Search settings. C<undef> selects the defaults. Each tolerance finite and at least 0. C<max_iter> and C<max_evals> at least 1.
B<Returns:> Hash ref: C<a>, C<b>, C<c> (three points), C<fa>, C<fb>, C<fc> (their values) and C<evaluations> (a count). C<fb> is not above C<fa> and C<fc>.
B<Errors:> C<InvalidInput>: C<a> or C<b> is not finite, C<a> equals C<b>, or an option is not valid. Give two different finite start points. C<NonFiniteValue>: C<f(a)> is not a finite number. Start where the rule is defined. C<IterationLimit>: The search used all C<max_evals> calls, for example when the curve only goes down. Start elsewhere, or raise C<max_evals>.

    my $f = sub { ( $_[0] - 2 )**2 };
    my $r = bracket_min( $f, 0, 0.1 );
    printf "a = %.4f, b = %.4f, c = %.4f\n", $r->{a}, $r->{b}, $r->{c};

=head2 bracket_min_f32

Single precision form of L</bracket_min>. Use C<bracket_min_f32(f, a, b, options)> with the same inputs, limits, outputs and errors. Example, with the setup above: C<< my $r = bracket_min_f32( $f, 0, 0.1 ); >>. Values are rounded to C<float>.

=head2 brent_min

Finds the lowest point of a curve with one valley, between two known limits, with few calls of your rule. Use it when your curve is smooth. B<Call:> C<brent_min(f, a, b, options)>.
B<Inputs:> C<f>: Your rule. It takes one number and gives one number. Gives a number for each input. C<a>: First start point or limit. Finite. Must differ from C<b>. C<b>: Second start point or limit. Finite. Must differ from C<a>. C<options>: Search settings. C<undef> selects the defaults. Each tolerance finite and at least 0. C<max_iter> and C<max_evals> at least 1.
B<Returns:> Hash ref: C<x> (best input), C<value> (its value), C<lo>, C<hi> (the last interval), C<iterations>, C<evaluations> (counts) and C<stop> (the reason, a number: 0 tolerance, 1 gradient, 2 small step, 3 no progress).
B<Errors:> C<InvalidInput>: C<a> or C<b> is not finite, C<a> equals C<b>, or an option is not valid. Give two different finite limits and valid options. C<NonFiniteValue>: The first value is not a finite number. Start where the rule is defined. C<IterationLimit>: The search reached C<max_iter> or C<max_evals>. Raise the limit, or loosen a tolerance.

    my $f = sub { ( $_[0] - 1 )**2 };
    my $r = brent_min( $f, -3, 3 );
    printf "x = %.4f, stop = %d\n", $r->{x}, $r->{stop};

=head2 brent_min_f32

Single precision form of L</brent_min>. Use C<brent_min_f32(f, a, b, options)> with the same inputs, limits, outputs and errors. Example, with the setup above: C<< my $r = brent_min_f32( $f, -3, 3 ); >>. Values are rounded to C<float>.

=head2 nelder_mead

Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it for rough or noisy rules. B<Call:> C<nelder_mead(f, x, options, work)>.
B<Inputs:> C<f>: Your rule. It takes the list of inputs and gives one number. Gives a number for each input. C<x>: The start point. The best point replaces it. At least 1 number. Each finite. C<options>: Search settings. C<undef> selects the defaults. Each tolerance finite and at least 0. C<max_iter> and C<max_evals> at least 1. C<work>: Spare numbers. The function uses them for its calculations. At least the work length of the function.
B<Returns:> Hash ref: C<value> (the best value), C<iterations>, C<evaluations>, C<jacobians> (counts), C<stop> (the reason, a number) and C<x> (the best point, also written into the array that you gave).
B<Errors:> C<InvalidInput>: C<x> is empty or holds a number that is not finite, an option is not valid, or C<work> is too short. Correct the input that the message names. C<NonFiniteValue>: The value at the start is not finite. Start where the rule is defined. C<IterationLimit>: The search reached C<max_iter> or C<max_evals>. Raise the limit, or loosen a tolerance.

    my $f = sub { ( $_[0][0] - 1 )**2 + ( $_[0][1] + 2 )**2 };
    my @x    = ( 0, 0 );
    my @work = (0) x nelder_mead_work_len(2);
    my $m = nelder_mead( $f, \@x, undef, \@work );
    printf "x = %.3f %.3f, stop = %d\n", @x, $m->{stop};

=head2 nelder_mead_f32

Single precision form of L</nelder_mead>. Use C<nelder_mead_f32(f, x, options, work)> with the same inputs, limits, outputs and errors. Example, with the setup above: C<< my $m = nelder_mead_f32( $f, \@x, undef, \@work ); >>. Values are rounded to C<float>.

=head2 nelder_mead_bounded

Finds the inputs that give the lowest value, when each input must stay between a lower and an upper bound. Use it when your rule is rough or noisy and the inputs have limits. B<Call:> C<nelder_mead_bounded(f, x, lower, upper, options, work)>.
B<Inputs:> C<f>: Your rule. It takes the list of inputs and gives one number. Gives a number for each input. C<x>: The start point. The best point replaces it. At least 1 number. Each finite. C<lower>: Lower bound of each input. Same length as C<x>. C<upper>: Upper bound of each input. Same length as C<x>. C<options>: Search settings. C<undef> selects the defaults. Each tolerance finite and at least 0. C<max_iter> and C<max_evals> at least 1. C<work>: Spare numbers. The function uses them for its calculations. At least the work length of the function.
B<Returns:> Hash ref: C<value> (the best value), C<iterations>, C<evaluations>, C<jacobians> (counts), C<stop> (the reason, a number) and C<x> (the best point, also written into the array that you gave).
B<Errors:> C<InvalidInput>: As for the unbounded function. Also a bound is not finite, C<lower> is above C<upper>, or C<x> is outside the box. C<NonFiniteValue>: The value at the start is not finite. C<IterationLimit>: The search reached C<max_iter> or C<max_evals>. Raise the limit, or loosen a tolerance.

    my $f = sub { ( $_[0][0] - 1 )**2 + ( $_[0][1] + 2 )**2 };
    my @x     = ( 2, -0.5 );
    my @lower = ( 1.5, -1 );
    my @upper = ( 3, 0 );
    my @work  = (0) x nelder_mead_work_len(2);
    my $m = nelder_mead_bounded( $f, \@x, \@lower, \@upper, undef, \@work );
    printf "x = %.2f %.2f, stop = %d\n", @x, $m->{stop};

=head2 nelder_mead_bounded_f32

Single precision form of L</nelder_mead_bounded>. Use C<nelder_mead_bounded_f32(f, x, lower, upper, options, work)> with the same inputs, limits, outputs and errors. Example, with the setup above: C<< my $m = nelder_mead_bounded_f32( $f, \@x, \@lower, \@upper, undef, \@work ); >>. Values are rounded to C<float>.

=head2 nelder_mead_work_len

Tells you how many spare numbers C<nelder_mead> needs. Call it before you make the C<work> list. B<Call:> C<nelder_mead_work_len(n)>.
B<Inputs:> C<n>: The number of inputs. At least 1.
B<Returns:> A whole number: the length of C<work>, a count of numbers.
B<Errors:> This function gives no error.

    print "work length = ", nelder_mead_work_len(2), "\n";

=head2 nelder_mead_work_len_f32

Single precision form of L</nelder_mead_work_len>. Use C<nelder_mead_work_len_f32(n)> with the same inputs, limits, outputs and errors. Example, with the setup above: C<< print "work length = ", nelder_mead_work_len_f32(2), "\n"; >>. Both precision forms return the same element count.

=head2 powell

Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it when the rule is smooth. B<Call:> C<powell(f, x, options, work)>.
B<Inputs:> C<f>: Your rule. It takes the list of inputs and gives one number. Gives a number for each input. C<x>: The start point. The best point replaces it. At least 1 number. Each finite. C<options>: Search settings. C<undef> selects the defaults. Each tolerance finite and at least 0. C<max_iter> and C<max_evals> at least 1. C<work>: Spare numbers. The function uses them for its calculations. At least the work length of the function.
B<Returns:> Hash ref: C<value> (the best value), C<iterations>, C<evaluations>, C<jacobians> (counts), C<stop> (the reason, a number) and C<x> (the best point, also written into the array that you gave).
B<Errors:> C<InvalidInput>: C<x> is empty or holds a number that is not finite, an option is not valid, or C<work> is too short. Correct the input that the message names. C<NonFiniteValue>: The value at the start is not finite. Start where the rule is defined. C<IterationLimit>: The search reached C<max_iter> or C<max_evals>. Raise the limit, or loosen a tolerance.

    my $f = sub { ( $_[0][0] - 1 )**2 + ( $_[0][1] + 2 )**2 };
    my @x    = ( 0, 0 );
    my @work = (0) x powell_work_len(2);
    my $m = powell( $f, \@x, undef, \@work );
    printf "x = %.3f %.3f, stop = %d\n", @x, $m->{stop};

=head2 powell_f32

Single precision form of L</powell>. Use C<powell_f32(f, x, options, work)> with the same inputs, limits, outputs and errors. Example, with the setup above: C<< my $m = powell_f32( $f, \@x, undef, \@work ); >>. Values are rounded to C<float>.

=head2 powell_bounded

Finds the inputs that give the lowest value, when each input must stay between a lower and an upper bound. Use it when your rule is smooth and the inputs have limits. B<Call:> C<powell_bounded(f, x, lower, upper, options, work)>.
B<Inputs:> C<f>: Your rule. It takes the list of inputs and gives one number. Gives a number for each input. C<x>: The start point. The best point replaces it. At least 1 number. Each finite. C<lower>: Lower bound of each input. Same length as C<x>. C<upper>: Upper bound of each input. Same length as C<x>. C<options>: Search settings. C<undef> selects the defaults. Each tolerance finite and at least 0. C<max_iter> and C<max_evals> at least 1. C<work>: Spare numbers. The function uses them for its calculations. At least the work length of the function.
B<Returns:> Hash ref: C<value> (the best value), C<iterations>, C<evaluations>, C<jacobians> (counts), C<stop> (the reason, a number) and C<x> (the best point, also written into the array that you gave).
B<Errors:> C<InvalidInput>: As for the unbounded function. Also a bound is not finite, C<lower> is above C<upper>, or C<x> is outside the box. C<NonFiniteValue>: The value at the start is not finite. C<IterationLimit>: The search reached C<max_iter> or C<max_evals>. Raise the limit, or loosen a tolerance.

    my $f = sub { ( $_[0][0] - 1 )**2 + ( $_[0][1] + 2 )**2 };
    my @x     = ( 0.25, 0 );
    my @lower = ( 0, -3 );
    my @upper = ( 0.5, 3 );
    my @work  = (0) x powell_work_len(2);
    my $m = powell_bounded( $f, \@x, \@lower, \@upper, undef, \@work );
    printf "x = %.2f %.2f, stop = %d\n", @x, $m->{stop};

=head2 powell_bounded_f32

Single precision form of L</powell_bounded>. Use C<powell_bounded_f32(f, x, lower, upper, options, work)> with the same inputs, limits, outputs and errors. Example, with the setup above: C<< my $m = powell_bounded_f32( $f, \@x, \@lower, \@upper, undef, \@work ); >>. Values are rounded to C<float>.

=head2 powell_work_len

Tells you how many spare numbers C<powell> needs. Call it before you make the C<work> list. B<Call:> C<powell_work_len(n)>.
B<Inputs:> C<n>: The number of inputs. At least 1.
B<Returns:> A whole number: the length of C<work>, a count of numbers.
B<Errors:> This function gives no error.

    print "work length = ", powell_work_len(2), "\n";

=head2 powell_work_len_f32

Single precision form of L</powell_work_len>. Use C<powell_work_len_f32(n)> with the same inputs, limits, outputs and errors. Example, with the setup above: C<< print "work length = ", powell_work_len_f32(2), "\n"; >>. Both precision forms return the same element count.

=head2 levenberg_marquardt

Fits a model to your measurements, when you can give the slopes of the model. Use it to find the model values that match your data best. B<Call:> C<levenberg_marquardt(residual, jacobian, x, m, options, work)>.
B<Inputs:> C<residual>: Your rule. It writes the C<m> residuals for the model values in C<$x> into C<$r>. Writes C<m> finite numbers. C<jacobian>: Your rule. It writes the C<m> by C<n> table of slopes into C<$j>, row by row. Writes C<m> times C<n> numbers. C<x>: The start values of the model. The best values replace them. At least 1 number. Each finite. C<m>: The number of residuals. At least the length of C<x>. C<options>: Search settings. C<undef> selects the defaults. Each tolerance finite and at least 0. C<max_iter> and C<max_evals> at least 1. C<work>: Spare numbers. The function uses them for its calculations. At least the work length of the function.
B<Returns:> Hash ref: C<value> (the best value), C<iterations>, C<evaluations>, C<jacobians> (counts), C<stop> (the reason, a number) and C<x> (the best point, also written into the array that you gave).
B<Errors:> C<InvalidInput>: C<x> is empty or holds a number that is not finite, C<m> is less than the length of C<x>, an option is not valid, or C<work> is too short. Correct the input that the message names. C<NonFiniteValue>: The first residuals are not finite. Start where the model is defined. C<IterationLimit>: The search reached C<max_iter> or C<max_evals>. Raise the limit, or loosen a tolerance.

    my @p = (0);
    my @work = (0) x lm_work_len(2, 1);
    my $fit = levenberg_marquardt($residual, $jacobian, \@p, 2, undef, \@work);
    printf "parameter = %.4f\n", $p[0];

=head2 levenberg_marquardt_f32

Single precision form of L</levenberg_marquardt>. Use C<levenberg_marquardt_f32(residual, jacobian, x, m, options, work)> with the same inputs, limits, outputs and errors. Example, with the setup above: C<< my $fit = levenberg_marquardt_f32($residual, $jacobian, \@p, 2, undef, \@work); >>. Values are rounded to C<float>.

=head2 levenberg_marquardt_fd

Fits a model to your measurements, when you cannot give the slopes of the model. The library finds the slopes for you. Use it when slopes are hard to write. B<Call:> C<levenberg_marquardt_fd(residual, x, m, options, work)>.
B<Inputs:> C<residual>: Your rule. It writes the C<m> residuals into C<$r>. The library may call it near the edge of the allowed values. Writes C<m> finite numbers. C<x>: The start values of the model. The best values replace them. At least 1 number. Each finite. C<m>: The number of residuals. At least the length of C<x>. C<options>: Search settings. C<undef> selects the defaults. Each tolerance finite and at least 0. C<max_iter> and C<max_evals> at least 1. C<work>: Spare numbers. The function uses them for its calculations. At least the work length of the function.
B<Returns:> Hash ref: C<value> (the best value), C<iterations>, C<evaluations>, C<jacobians> (counts), C<stop> (the reason, a number) and C<x> (the best point, also written into the array that you gave).
B<Errors:> C<InvalidInput>: C<x> is empty or holds a number that is not finite, C<m> is less than the length of C<x>, an option is not valid, or C<work> is too short. Correct the input that the message names. C<NonFiniteValue>: A residual is not finite. Start where the model is defined. C<IterationLimit>: The search reached C<max_iter> or C<max_evals>. Raise the limit, or loosen a tolerance.

    my @p = (0);
    my @work = (0) x lm_work_len(2, 1);
    my $fit = levenberg_marquardt_fd($residual, \@p, 2, undef, \@work);
    printf "parameter = %.4f\n", $p[0];

=head2 levenberg_marquardt_fd_f32

Single precision form of L</levenberg_marquardt_fd>. Use C<levenberg_marquardt_fd_f32(residual, x, m, options, work)> with the same inputs, limits, outputs and errors. Example, with the setup above: C<< my $fit = levenberg_marquardt_fd_f32($residual, \@p, 2, undef, \@work); >>. Values are rounded to C<float>.

=head2 levenberg_marquardt_weighted

Fits a model to your measurements, when some measurements are more sure than others. Give a weight to each measurement. A larger weight gives it more effect. B<Call:> C<levenberg_marquardt_weighted(residual, jacobian, weights, x, m, options, work)>.
B<Inputs:> C<residual>: Your rule. It writes the C<m> residuals for the model values in C<$x> into C<$r>. Writes C<m> finite numbers. C<jacobian>: Your rule. It writes the C<m> by C<n> table of slopes into C<$j>, row by row. Writes C<m> times C<n> numbers. C<weights>: One weight for each residual. C<m> numbers. Finite, above 0. C<x>: The start values of the model. The best values replace them. At least 1 number. Each finite. C<m>: The number of residuals. At least the length of C<x>. C<options>: Search settings. C<undef> selects the defaults. Each tolerance finite and at least 0. C<max_iter> and C<max_evals> at least 1. C<work>: Spare numbers. The function uses them for its calculations. At least the work length of the function.
B<Returns:> Hash ref: C<value> (the best value), C<iterations>, C<evaluations>, C<jacobians> (counts), C<stop> (the reason, a number) and C<x> (the best point, also written into the array that you gave).
B<Errors:> C<InvalidInput>: C<x> is empty or holds a number that is not finite, C<m> is less than the length of C<x>, an option is not valid, or C<work> is too short. Correct the input that the message names. C<NonFiniteValue>: The first residuals are not finite. C<IterationLimit>: The search reached C<max_iter> or C<max_evals>. Raise the limit, or loosen a tolerance.

    my @p = (0);
    my @work = (0) x lm_work_len(2, 1);
    my $fit = levenberg_marquardt_weighted($residual, $jacobian, [1, 2], \@p, 2, undef, \@work);
    printf "parameter = %.4f\n", $p[0];

=head2 levenberg_marquardt_weighted_f32

Single precision form of L</levenberg_marquardt_weighted>. Use C<levenberg_marquardt_weighted_f32(residual, jacobian, weights, x, m, options, work)> with the same inputs, limits, outputs and errors. Example, with the setup above: C<< my $fit = levenberg_marquardt_weighted_f32($residual, $jacobian, [1, 2], \@p, 2, undef, \@work); >>. Values are rounded to C<float>.

=head2 levenberg_marquardt_robust

Fits a model to your measurements, when a few measurements may be far wrong. A loss rule reduces the effect of those measurements. B<Call:> C<levenberg_marquardt_robust(residual, jacobian, loss, f_scale, x, m, options, work)>.
B<Inputs:> C<residual>: Your rule. It writes the C<m> residuals for the model values in C<$x> into C<$r>. Writes C<m> finite numbers. C<jacobian>: Your rule. It writes the C<m> by C<n> table of slopes into C<$j>, row by row. Writes C<m> times C<n> numbers. C<loss>: The loss rule: 0 linear, 1 soft L1, 2 Huber, 3 Cauchy, 4 arctan. A rule from the list. C<f_scale>: The size of a residual that you accept as normal. Finite, above 0. C<x>: The start values of the model. The best values replace them. At least 1 number. Each finite. C<m>: The number of residuals. At least the length of C<x>. C<options>: Search settings. C<undef> selects the defaults. Each tolerance finite and at least 0. C<max_iter> and C<max_evals> at least 1. C<work>: Spare numbers. The function uses them for its calculations. At least the work length of the function.
B<Returns:> Hash ref: C<value> (the best value), C<iterations>, C<evaluations>, C<jacobians> (counts), C<stop> (the reason, a number) and C<x> (the best point, also written into the array that you gave).
B<Errors:> C<InvalidInput>: C<x> is empty or holds a number that is not finite, C<m> is less than the length of C<x>, an option is not valid, or C<work> is too short. Correct the input that the message names. C<NonFiniteValue>: The first residuals are not finite. C<IterationLimit>: The search reached C<max_iter> or C<max_evals>. Raise the limit, or loosen a tolerance.

    my @p = (0);
    my @work = (0) x lm_robust_work_len(2, 1);
    my $fit = levenberg_marquardt_robust($residual, $jacobian, 2, 1, \@p, 2, undef, \@work);
    printf "parameter = %.4f\n", $p[0];

=head2 levenberg_marquardt_robust_f32

Single precision form of L</levenberg_marquardt_robust>. Use C<levenberg_marquardt_robust_f32(residual, jacobian, loss, f_scale, x, m, options, work)> with the same inputs, limits, outputs and errors. Example, with the setup above: C<< my $fit = levenberg_marquardt_robust_f32($residual, $jacobian, 2, 1, \@p, 2, undef, \@work); >>. Values are rounded to C<float>.

=head2 lm_work_len

Tells you how many spare numbers the two fitting functions need. Call it before you make the C<work> list. B<Call:> C<lm_work_len(m, n)>.
B<Inputs:> C<m>: The number of residuals. At least the length of C<x>. C<n>: The number of inputs. At least 1.
B<Returns:> A whole number: the length of C<work>, a count of numbers.
B<Errors:> This function gives no error.

    print "work length = ", lm_work_len( 4, 2 ), "\n";

=head2 lm_work_len_f32

Single precision form of L</lm_work_len>. Use C<lm_work_len_f32(m, n)> with the same inputs, limits, outputs and errors. Example, with the setup above: C<< print "work length = ", lm_work_len_f32( 4, 2 ), "\n"; >>. Both precision forms return the same element count.

=head2 lm_robust_work_len

Tells you how many spare numbers C<levenberg_marquardt_robust> needs. Call it before you make the C<work> list. B<Call:> C<lm_robust_work_len(m, n)>.
B<Inputs:> C<m>: The number of residuals. At least the length of C<x>. C<n>: The number of inputs. At least 1.
B<Returns:> A whole number: the length of C<work> for the robust function, a count of numbers.
B<Errors:> This function gives no error.

    print "work length = ", lm_robust_work_len( 4, 2 ), "\n";

=head2 lm_robust_work_len_f32

Single precision form of L</lm_robust_work_len>. Use C<lm_robust_work_len_f32(m, n)> with the same inputs, limits, outputs and errors. Example, with the setup above: C<< print "work length = ", lm_robust_work_len_f32( 4, 2 ), "\n"; >>. Both precision forms return the same element count.

=head2 covariance

Tells you how uncertain your fitted values are. Use it after a fit, to give error bars to the values. B<Call:> C<covariance(jac, m, n, cost, cov, work)>.
B<Inputs:> C<jac>: The table of slopes at the fitted values, C<m> rows and C<n> columns, row by row. At least C<m> times C<n> numbers. C<m>: The number of residuals. More than C<n>. C<n>: The number of model values. At least 1. C<cost>: Half the sum of the squared residuals. Finite, at least 0. C<cov>: The output covariance table. At least C<n> times C<n> places. C<work>: Spare numbers. The function uses them for its calculations. At least the work length of the function.
B<Returns:> C<undef>. The output array holds the answer.
B<Errors:> C<InvalidInput>: C<n> is 0, C<m> is not more than C<n>, a list is too short, or C<cost> is not finite or is below 0. Correct the input that the message names. C<NotPositiveDefinite>: The slope table is singular, for example a column is all zeros. Change the model so that each value has an effect.

    my @jac  = ( 0, 1, 1, 1, 2, 1, 3, 1 );
    my @cov  = (0) x 4;
    my @work = (0) x 6;
    covariance( \@jac, 4, 2, 0.1, \@cov, \@work );
    printf "cov = %.4f %.4f %.4f\n", @cov[ 0, 1, 3 ];

=head2 covariance_f32

Single precision form of L</covariance>. Use C<covariance_f32(jac, m, n, cost, cov, work)> with the same inputs, limits, outputs and errors. Example, with the setup above: C<< covariance_f32( \@jac, 4, 2, 0.1, \@cov, \@work ); >>. Values are rounded to C<float>.

=head2 covariance_unscaled

Gives the covariance table without the scale of the residuals. Use it when you know the size of the measurement error. B<Call:> C<covariance_unscaled(jac, m, n, cov, work)>.
B<Inputs:> C<jac>: The table of slopes at the fitted values, C<m> rows and C<n> columns, row by row. At least C<m> times C<n> numbers. C<m>: The number of residuals. More than C<n>. C<n>: The number of model values. At least 1. C<cov>: The output covariance table. At least C<n> times C<n> places. C<work>: Spare numbers. The function uses them for its calculations. At least the work length of the function.
B<Returns:> C<undef>. The output array holds the answer.
B<Errors:> C<InvalidInput>: C<n> is 0, C<m> is not more than C<n>, or a list is too short. C<NotPositiveDefinite>: The slope table is singular. Change the model so that each value has an effect.

    my @jac  = ( 0, 1, 1, 1, 2, 1, 3, 1 );
    my @cov  = (0) x 4;
    my @work = (0) x 6;
    covariance_unscaled( \@jac, 4, 2, \@cov, \@work );
    printf "cov = %.4f %.4f %.4f\n", @cov[ 0, 1, 3 ];

=head2 covariance_unscaled_f32

Single precision form of L</covariance_unscaled>. Use C<covariance_unscaled_f32(jac, m, n, cov, work)> with the same inputs, limits, outputs and errors. Example, with the setup above: C<< covariance_unscaled_f32( \@jac, 4, 2, \@cov, \@work ); >>. Values are rounded to C<float>.

=head2 standard_errors

Gives the error bar of each fitted value from the covariance table. B<Call:> C<standard_errors(cov, n, se)>.
B<Inputs:> C<cov>: The covariance table, row by row. At least C<n> times C<n> numbers. C<n>: The number of model values. At least 1. C<se>: The output list of error bars. At least C<n> places.
B<Returns:> C<undef>. The output array holds the answer.
B<Errors:> C<InvalidInput>: C<n> is 0, or a list is too short.

    my @cov = ( 0.02, -0.03, -0.03, 0.07 );
    my @se  = (0) x 2;
    standard_errors( \@cov, 2, \@se );
    printf "se = %.4f %.4f\n", @se;

=head2 standard_errors_f32

Single precision form of L</standard_errors>. Use C<standard_errors_f32(cov, n, se)> with the same inputs, limits, outputs and errors. Example, with the setup above: C<< standard_errors_f32( \@cov, 2, \@se ); >>. Values are rounded to C<float>.

=head2 correlation

Tells how strongly two fitted values move together, on a scale from -1 to 1. B<Call:> C<correlation(cov, n, corr)>.
B<Inputs:> C<cov>: The covariance table, row by row. At least C<n> times C<n> numbers. C<n>: The number of model values. At least 1. C<corr>: The output correlation table, row by row. At least C<n> times C<n> places.
B<Returns:> C<undef>. The output array holds the answer.
B<Errors:> C<InvalidInput>: C<n> is 0, a list is too short, or a diagonal number of C<cov> is not above 0.

    my @cov  = ( 0.02, -0.03, -0.03, 0.07 );
    my @corr = (0) x 4;
    correlation( \@cov, 2, \@corr );
    printf "corr = %.4f %.4f\n", @corr[ 0, 1 ];

=head2 correlation_f32

Single precision form of L</correlation>. Use C<correlation_f32(cov, n, corr)> with the same inputs, limits, outputs and errors. Example, with the setup above: C<< correlation_f32( \@cov, 2, \@corr ); >>. Values are rounded to C<float>.

=head2 gradient_fd

Finds the slopes of a rule with several inputs, at one point. Use it to check a slope or to feed a method that needs slopes. B<Call:> C<gradient_fd(f, x, g)>.
B<Inputs:> C<f>: Your rule. It takes the list of inputs and gives one number. Gives a number for each input. C<x>: The point. The function restores it at the end. At least 1 number. Each finite. C<g>: The output list of slopes. At least as many places as C<x>.
B<Returns:> A whole number: the number of evaluations, a count. The slopes are in C<@g>.
B<Errors:> C<InvalidInput>: C<x> is empty or holds a number that is not finite, or an output list is too short. Correct the input that the message names. C<NonFiniteValue>: A value of C<f> is not finite. Use points where the rule is defined.

    my $f = sub { $_[0][0]**2 + 3 * $_[0][1] };
    my @x = ( 1, 2 );
    my @g = (0) x 2;
    my $n = gradient_fd( $f, \@x, \@g );
    printf "g = %.3f %.3f, evaluations = %d\n", @g, $n;

=head2 gradient_fd_f32

Single precision form of L</gradient_fd>. Use C<gradient_fd_f32(f, x, g)> with the same inputs, limits, outputs and errors. Example, with the setup above: C<< my $n = gradient_fd_f32( $f, \@x, \@g ); >>. Values are rounded to C<float>.

=head2 gradient_richardson

Finds the slopes of a rule with several inputs, at one point, with a smaller error than C<gradient_fd>. It uses more calls of your rule. B<Call:> C<gradient_richardson(f, x, g)>.
B<Inputs:> C<f>: Your rule. It takes the list of inputs and gives one number. Gives a number for each input. C<x>: The point. The function restores it at the end. At least 1 number. Each finite. C<g>: The output list of slopes. At least as many places as C<x>.
B<Returns:> A whole number: the number of evaluations, a count. The slopes are in C<@g>.
B<Errors:> C<InvalidInput>: C<x> is empty or holds a number that is not finite, or an output list is too short. Correct the input that the message names. C<NonFiniteValue>: A value of C<f> is not finite. Use points where the rule is defined.

    my $f = sub { $_[0][0]**2 + 3 * $_[0][1] };
    my @x = ( 1, 2 );
    my @g = (0) x 2;
    my $n = gradient_richardson( $f, \@x, \@g );
    printf "g = %.3f %.3f, evaluations = %d\n", @g, $n;

=head2 gradient_richardson_f32

Single precision form of L</gradient_richardson>. Use C<gradient_richardson_f32(f, x, g)> with the same inputs, limits, outputs and errors. Example, with the setup above: C<< my $n = gradient_richardson_f32( $f, \@x, \@g ); >>. Values are rounded to C<float>.

=head2 derivative_richardson

Finds the slope of a rule with one input, at one point, with a small error. B<Call:> C<derivative_richardson(f, x)>.
B<Inputs:> C<f>: Your rule. It takes one number and gives one number. Gives a number for each input. C<x>: The point. Finite.
B<Returns:> Hash ref: C<value> (the slope) and C<evaluations> (a count).
B<Errors:> C<InvalidInput>: C<x> is not finite. C<NonFiniteValue>: A value of C<f> is not finite. Use a point where the rule is defined.

    my $r = derivative_richardson( sub { $_[0]**3 }, 2 );
    printf "derivative = %.4f, evaluations = %d\n", $r->{value}, $r->{evaluations};

=head2 derivative_richardson_f32

Single precision form of L</derivative_richardson>. Use C<derivative_richardson_f32(f, x)> with the same inputs, limits, outputs and errors. Example, with the setup above: C<< my $r = derivative_richardson_f32( sub { $_[0]**3 }, 2 ); >>. Values are rounded to C<float>.

=head2 jacobian_fd

Finds the table of slopes of a rule that gives several results, at one point. Use it to find slopes for a fit when you cannot write them. B<Call:> C<jacobian_fd(f, x, r0, jac, work)>.
B<Inputs:> C<f>: Your rule. It writes a list of results into C<r>. Works a little to each side of C<x>. C<x>: The point. The function restores it at the end. At least 1 number. Each finite. C<r0>: The results of C<f> at C<x>. Not empty. Up to date. C<jac>: The output table of slopes, row by row. At least C<m> times C<n> places. C<work>: Spare numbers. The function uses them for its calculations. At least the work length of the function.
B<Returns:> A whole number: the number of evaluations (one for each input). The table is in C<@jac>.
B<Errors:> C<InvalidInput>: C<x> is empty or holds a number that is not finite, C<r0> is empty, or C<jac> or C<work> is too short. C<NonFiniteValue>: A result of C<f> is not finite.

    my $f = sub { @{ $_[1] }[ 0, 1 ] = ( $_[0][0]**2 + $_[0][1], $_[0][0] * $_[0][1] ); return; };
    my @x    = ( 1, 2 );
    my @r0   = ( 3, 2 );
    my @jac  = (0) x 4;
    my @work = (0) x 2;
    my $n = jacobian_fd( $f, \@x, \@r0, \@jac, \@work );
    printf "jac = %.3f %.3f %.3f %.3f, evaluations = %d\n", @jac, $n;

=head2 jacobian_fd_f32

Single precision form of L</jacobian_fd>. Use C<jacobian_fd_f32(f, x, r0, jac, work)> with the same inputs, limits, outputs and errors. Example, with the setup above: C<< my $n = jacobian_fd_f32( $f, \@x, \@r0, \@jac, \@work ); >>. Values are rounded to C<float>.

=head2 hessian_fd

Finds the table of second slopes of a rule with several inputs, at one point. Use it to see how curved the rule is. B<Call:> C<hessian_fd(f, x, hess)>.
B<Inputs:> C<f>: Your rule. It takes the list of inputs and gives one number. Gives a number for each input. C<x>: The point. The function restores it at the end. At least 1 number. Each finite. C<hess>: The output table of second slopes. At least C<n> times C<n> places.
B<Returns:> A whole number: the number of evaluations, a count. The table is in C<@hess>.
B<Errors:> C<InvalidInput>: C<x> is empty or holds a number that is not finite, or an output list is too short. Correct the input that the message names. C<NonFiniteValue>: A value of C<f> is not finite.

    my $f = sub { $_[0][0]**2 + $_[0][0] * $_[0][1] + $_[0][1]**2 };
    my @x = ( 1, 2 );
    my @h = (0) x 4;
    my $n = hessian_fd( $f, \@x, \@h );
    printf "h = %.2f %.2f %.2f %.2f, evaluations = %d\n", @h, $n;

=head2 hessian_fd_f32

Single precision form of L</hessian_fd>. Use C<hessian_fd_f32(f, x, hess)> with the same inputs, limits, outputs and errors. Example, with the setup above: C<< my $n = hessian_fd_f32( $f, \@x, \@h ); >>. Values are rounded to C<float>.

=head2 cholesky_factor

Splits a symmetric matrix into a triangle that you can reuse. Use it as the first step to solve equations with that matrix, as many times as you wish. B<Call:> C<cholesky_factor(a, n)>.
B<Inputs:> C<a>: The matrix, row by row. The lower triangle is replaced by the factor. At least C<n> times C<n> numbers. Only the lower triangle counts. C<n>: The size of the matrix. At least 1.
B<Returns:> C<undef>. The output array holds the answer.
B<Errors:> C<InvalidInput>: C<n> is 0, or C<a> is too short. C<NotPositiveDefinite>: The matrix is not positive definite: a pivot is not above zero, or is not a number. Some columns of C<a> may then be changed.

    my @a = ( 4, 2, 2, 3 );
    cholesky_factor( \@a, 2 );
    printf "l = %.4f %.4f %.4f\n", @a[ 0, 2, 3 ];

=head2 cholesky_factor_f32

Single precision form of L</cholesky_factor>. Use C<cholesky_factor_f32(a, n)> with the same inputs, limits, outputs and errors. Example, with the setup above: C<< cholesky_factor_f32( \@a, 2 ); >>. Values are rounded to C<float>.

=head2 cholesky_solve

Solves a set of equations that has a symmetric matrix, after you have split the matrix. Use it for each new right-hand side. B<Call:> C<cholesky_solve(l, n, b)>.
B<Inputs:> C<l>: The factor from C<cholesky_factor>, row by row. At least C<n> times C<n> numbers. C<n>: The size of the matrix. At least 1. C<b>: The right-hand side. The answer replaces it. At least C<n> numbers.
B<Returns:> C<undef>. The answer is in C<@b>. Its units are the units of C<b> divided by the units of the matrix.
B<Errors:> C<InvalidInput>: C<n> is 0, or C<l> or C<b> is too short. C<b> is not changed. The function does not check that the factor is good.

    my @a = ( 4, 2, 2, 3 );
    cholesky_factor( \@a, 2 );
    my @b = ( 2, 1 );
    cholesky_solve( \@a, 2, \@b );
    printf "b = %.4f %.4f\n", @b;

=head2 cholesky_solve_f32

Single precision form of L</cholesky_solve>. Use C<cholesky_solve_f32(l, n, b)> with the same inputs, limits, outputs and errors. Example, with the setup above: C<< cholesky_solve_f32( \@a, 2, \@b ); >>. Values are rounded to C<float>.

=head2 cholesky_logdet

Gives the logarithm of the determinant of a matrix that you split. Use it for likelihood values. B<Call:> C<cholesky_logdet(l, n)>.
B<Inputs:> C<l>: The factor from C<cholesky_factor>, row by row. At least C<n> times C<n> numbers. C<n>: The size of the matrix. At least 1.
B<Returns:> A number: the natural logarithm of the determinant of the matrix, with no units.
B<Errors:> C<InvalidInput>: C<n> is 0, or C<l> is too short.

    my @a = ( 4, 2, 2, 3 );
    cholesky_factor( \@a, 2 );
    printf "logdet = %.4f\n", cholesky_logdet( \@a, 2 );

=head2 cholesky_logdet_f32

Single precision form of L</cholesky_logdet>. Use C<cholesky_logdet_f32(l, n)> with the same inputs, limits, outputs and errors. Example, with the setup above: C<< printf "logdet = %.4f\n", cholesky_logdet_f32( \@a, 2 ); >>. Values are rounded to C<float>.

=head2 cholesky_inverse

Gives the inverse of a matrix that you split. Prefer C<cholesky_solve> when you only need the answer to equations. B<Call:> C<cholesky_inverse(l, n, out)>.
B<Inputs:> C<l>: The factor from C<cholesky_factor>, row by row. At least C<n> times C<n> numbers. C<n>: The size of the matrix. At least 1. C<out>: The output matrix, row by row. At least C<n> times C<n> places.
B<Returns:> C<undef>. The output array holds the answer.
B<Errors:> C<InvalidInput>: C<n> is 0, or C<l> or C<out> is too short.

    my @a = ( 4, 2, 2, 3 );
    cholesky_factor( \@a, 2 );
    my @out = (0) x 4;
    cholesky_inverse( \@a, 2, \@out );
    printf "inverse = %.4f %.4f %.4f\n", @out[ 0, 1, 3 ];

=head2 cholesky_inverse_f32

Single precision form of L</cholesky_inverse>. Use C<cholesky_inverse_f32(l, n, out)> with the same inputs, limits, outputs and errors. Example, with the setup above: C<< cholesky_inverse_f32( \@a, 2, \@out ); >>. Values are rounded to C<float>.

=head2 cholesky_rank1_update

Updates a factor when you add one outer product to the matrix. It costs less than a new factorization. B<Call:> C<cholesky_rank1_update(l, n, v)>.
B<Inputs:> C<l>: The factor from C<cholesky_factor>, row by row. At least C<n> times C<n> numbers. C<n>: The size of the matrix. At least 1. C<v>: The update vector. At least C<n> numbers.
B<Returns:> C<undef>. The factor in C<@l> changes to the factor of the matrix plus C<v> times its mirror.
B<Errors:> C<InvalidInput>: C<n> is 0, or C<l> or C<v> is too short. C<NotPositiveDefinite>: The updated matrix is not positive definite.

    my @a = ( 4, 2, 2, 3 );
    cholesky_factor( \@a, 2 );
    my @v = ( 1, 0 );
    cholesky_rank1_update( \@a, 2, \@v );
    printf "l = %.4f %.4f %.4f\n", @a[ 0, 2, 3 ];

=head2 cholesky_rank1_update_f32

Single precision form of L</cholesky_rank1_update>. Use C<cholesky_rank1_update_f32(l, n, v)> with the same inputs, limits, outputs and errors. Example, with the setup above: C<< cholesky_rank1_update_f32( \@a, 2, \@v ); >>. Values are rounded to C<float>.

=head1 ERRORS

A nonzero C status throws a blessed hash object derived from L<Math::RiceMath::OptimSmall::Error>.
The following classes use the prefix C<Math::RiceMath::OptimSmall::Error::>:

=over 4

=item C<InvalidInput>

An argument or option is invalid. C<field> names the core input or option.

=item C<NonFiniteValue>

A required objective or residual value is not finite.

=item C<IterationLimit>

The search reached its iteration or evaluation limit. Array changes remain available.
The Perl wrapper throws before it returns a result hash. The exception has no best-result accessor.

=item C<NotPositiveDefinite>

A matrix pivot is not positive. C<index> gives the failed column when present.

=item C<NullPointer>

A required C pointer is null. Report this call fault as an issue.

=item C<Panic>

The C library caught an internal Rust panic. Report it as an issue.

=item C<UnknownError>

The C error kind is unknown. Report it as an issue.

=item C<LibraryNotFound>

The loader did not find the shared library. The message gives paths and installation hints.
This exception has a message only. The C detail accessors return C<undef>.

=item C<Ok>

This class exists for C status kind 0. Successful public calls do not throw it.

=back

C<status> is the full C status. C<kind> is its low byte.
C<kind_name> is a name such as C<invalid_input>.
C<field> and C<reason> give the core input name and reason text.
C<position> is the zero-based C argument position when encoded in the status.
It is not a matrix column. C<index> holds that column.
C<expected> and C<found> hold counts when supplied.
C<expected_value> and C<found_value> hold numerical details when supplied.
Each field has a method with the same name. Absent fields return C<undef>.
String conversion gives the message. A callback exception is passed through unchanged.

    my $ok = eval { golden(sub { $_[0] }, 1, 1); 1 };
    if (!$ok && ref $@ && $@->isa('Math::RiceMath::OptimSmall::Error::InvalidInput')) {
        print $@->field, ': ', $@->reason, "\n";
    }

=head1 NUMBER TYPES AND ACCURACY

All numerical values are Perl numbers. The default functions pass values as C<double>. The C<_f32> forms pass values as C<float> and round inputs and outputs to single precision. There is no exact-integer, decimal-string or arbitrary-precision numerical interface. Numeric strings follow Perl and FFI numeric conversion. They do not preserve decimal accuracy. Dimensions and lengths use C<size_t>. Counts and limits use C<uint32_t>. Give whole numbers in the range of the native type. Strings are not returned as exact counts. Arrays change in place. You choose the units of inputs, residuals and objective values.

Options are a hash reference. Omitted fields keep the C defaults:

=over 4

=item C<xtol_abs>, C<xtol_rel>

Absolute and relative position tolerances. Each defaults to the square root of machine epsilon.

=item C<ftol_abs>, C<ftol_rel>

Absolute and relative value tolerances. Each defaults to machine epsilon.

=item C<gtol>

Gradient tolerance for fitting. Default: 0.

=item C<max_iter>, C<max_evals>

Positive whole-number limits. Defaults: 10000 iterations and 100000 evaluations.

=back

Machine epsilon is C<2^-52> for double precision and C<2^-23> for single precision.
Absolute tolerances have the units of the quantity. Relative tolerances have no unit.
The module returns the numbers of the compiled Rust core. It has no second implementation.
Rust validation compares results with independent 70-digit reference calculations.
The Perl replay test compares stored Rust rows in both precisions, including every successful result bit.
For 14 iteration-limit rows it also checks the failure message and best point left in the array.
Accuracy depends on the method, the tolerances, the scale and the conditioning of the problem.
See the user page for the function bounds. No universal decimal-digit guarantee is made.

=head1 SEE ALSO

L<Math::RiceMath::OptimSmall::Error>, L<Math::RiceMath::OptimSmall::FFI>, L<Math::RiceMath>.

L<https://github.com/ricemath/ricemath-optim-small/blob/HEAD/docs/perl.md>

L<https://ricemath.com/>

=head1 SUPPORT

Report faults and ask questions at L<https://github.com/ricemath/ricemath-optim-small/issues>.
The module page is L<https://metacpan.org/pod/Math::RiceMath::OptimSmall>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice.
Licensed under MIT OR Apache-2.0.
L<https://justanyone.com> is the author's home page.

=cut
