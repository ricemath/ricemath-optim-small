package Math::RiceMath::OptimSmall;
use 5.020;
use strict;
use warnings;
use Exporter qw(import);
use Symbol   qw(qualify_to_ref);
use Math::RiceMath::OptimSmall::FFI;
our $VERSION = '0.1.0';
our @EXPORT_OK;
my @table = (
    [ 'golden',                'f a b options', '1 ctx a b options res',   'Scalar' ],
    [ 'bracket_min',           'f a b options', '1 ctx a b options res',   'Bracket' ],
    [ 'brent_min',             'f a b options', '1 ctx a b options res',   'Scalar' ],
    [ 'gradient_richardson',   'f x g',         '2 ctx +x #x +g #g evals', 'count' ],
    [ 'derivative_richardson', 'f x',           '1 ctx x val evals',       'derivative' ],
    [ 'gradient_fd',           'f x g',         '2 ctx +x #x +g #g evals', 'count' ],
    [   'jacobian_fd', 'f x r0 jac work', '3 ctx +x #x +r0 #r0 +jac #jac +work #work evals',
        'count'
    ],
    [ 'hessian_fd',            'f x hess', '2 ctx +x #x +hess #hess evals', 'count' ],
    [ 'cholesky_factor',       'a n',      '+a #a n',                       'none' ],
    [ 'cholesky_solve',        'l n b',    '+l #l n +b #b',                 'none' ],
    [ 'cholesky_logdet',       'l n',      '+l #l n val',                   'value' ],
    [ 'cholesky_inverse',      'l n out',  '+l #l n +out #out',             'none' ],
    [ 'cholesky_rank1_update', 'l n v',    '+l #l n +v #v',                 'none' ],

);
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

Math::RiceMath::OptimSmall - Small, dense numerical optimization through the C library

=head1 SYNOPSIS

    use Math::RiceMath::OptimSmall qw(golden);
    my $minimum = golden(sub { ($_[0] - 2)**2 }, 0, 4);

=head1 DESCRIPTION

Functions are optional exports. Pass arrays as array references; mutable arrays
are updated in place, including core mutations on error. Matrices are row-major.
The _f32 forms use float arithmetic. Options are an optional hash reference of
C option fields, with omitted fields initialized to the precision's defaults.

Scalar callbacks receive a number. Objective callbacks on arrays receive an
array reference. The Jacobian callback receives input and output array references
and fills every output entry. Callbacks run synchronously; exceptions are caught
inside the callback and rethrown unchanged after the C call.

=head1 FUNCTIONS

=head2 golden(f, a, b, options), golden_f32

Calls C<golden> through the C library.

=head2 bracket_min(f, a, b, options), bracket_min_f32

Calls C<bracket_min> through the C library.

=head2 brent_min(f, a, b, options), brent_min_f32

Calls C<brent_min> through the C library.

=head2 gradient_richardson(f, x, g), gradient_richardson_f32

Calls C<gradient_richardson> through the C library.

=head2 derivative_richardson(f, x), derivative_richardson_f32

Calls C<derivative_richardson> through the C library.

=head2 gradient_fd(f, x, g), gradient_fd_f32

Calls C<gradient_fd> through the C library.

=head2 jacobian_fd(f, x, r0, jac, work), jacobian_fd_f32

Calls C<jacobian_fd> through the C library.

=head2 hessian_fd(f, x, hess), hessian_fd_f32

Calls C<hessian_fd> through the C library.

=head2 cholesky_factor(a, n), cholesky_factor_f32

Calls C<cholesky_factor> through the C library.

=head2 cholesky_solve(l, n, b), cholesky_solve_f32

Calls C<cholesky_solve> through the C library.

=head2 cholesky_logdet(l, n), cholesky_logdet_f32

Calls C<cholesky_logdet> through the C library.

=head2 cholesky_inverse(l, n, out), cholesky_inverse_f32

Calls C<cholesky_inverse> through the C library.

=head2 cholesky_rank1_update(l, n, v), cholesky_rank1_update_f32

Calls C<cholesky_rank1_update> through the C library.

Minimizers return hash references: x, value, lo, hi, iterations, evaluations,
stop. Brackets return a, b, c, fa, fb, fc, evaluations. Derivative Richardson
returns value and evaluations in a hash reference. Gradient, Jacobian and Hessian
functions return evaluation counts. Logdet returns a number; other Cholesky
functions return undef and write their caller-owned arrays.

=head1 ERRORS

Nonzero C status throws a Math::RiceMath::OptimSmall::Error subclass:
InvalidInput, NonFiniteValue, IterationLimit, NotPositiveDefinite, NullPointer,
Panic or UnknownError. Accessors expose status, kind, kind_name, field, reason,
position and present numeric detail fields. LibraryNotFound names both lookup
locations. Callback exceptions are rethrown unchanged, including exception objects.

=head1 LICENSE

MIT OR Apache-2.0

Copyright Kevin J. Rice.

=cut
