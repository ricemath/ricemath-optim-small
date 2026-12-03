package Math::RiceMath::OptimSmall::Error;
use 5.020;
use strict;
use warnings;
use Symbol qw(qualify_to_ref);
use overload q{""} => sub { return $_[0]->{message}; }, fallback => 1;
my @classes
    = qw(Ok InvalidInput NonFiniteValue IterationLimit NotPositiveDefinite NullPointer Panic UnknownError);
my @names
    = qw(ok invalid_input non_finite_value iteration_limit not_positive_definite null_pointer panic unknown_error);

for my $key (
    qw(status kind kind_name field reason position expected found index expected_value found_value))
{
    *{ qualify_to_ref( $key, __PACKAGE__ ) } = sub { return $_[0]->{$key}; };
}

sub throw {
    my ( $class, $status, $detail ) = @_;
    my $kind  = $status & 255;
    my %error = (
        status    => $status,
        kind      => $kind,
        kind_name => $names[$kind],
        field     => $detail->field,
        reason    => $detail->reason
    );
    $error{position} = ( $status >> 8 ) - 1 if $status >> 8;
    my $bit = 1;
    for my $key (qw(expected found index expected_value found_value)) {
        $error{$key} = $detail->$key if $detail->set & $bit;
        $bit *= 2;
    }
    $error{message} = "$error{kind_name}: $error{field} $error{reason}";
    die bless \%error, $class . q{::} . $classes[$kind];
}

sub missing {
    my ( $class, $message ) = @_;
    die bless { message => $message }, $class . '::LibraryNotFound';
}

package Math::RiceMath::OptimSmall::Error::InvalidInput;
our @ISA = qw(Math::RiceMath::OptimSmall::Error);

package Math::RiceMath::OptimSmall::Error::NonFiniteValue;
our @ISA = qw(Math::RiceMath::OptimSmall::Error);

package Math::RiceMath::OptimSmall::Error::IterationLimit;
our @ISA = qw(Math::RiceMath::OptimSmall::Error);

package Math::RiceMath::OptimSmall::Error::NotPositiveDefinite;
our @ISA = qw(Math::RiceMath::OptimSmall::Error);

package Math::RiceMath::OptimSmall::Error::NullPointer;
our @ISA = qw(Math::RiceMath::OptimSmall::Error);

package Math::RiceMath::OptimSmall::Error::Panic;
our @ISA = qw(Math::RiceMath::OptimSmall::Error);

package Math::RiceMath::OptimSmall::Error::UnknownError;
our @ISA = qw(Math::RiceMath::OptimSmall::Error);

package Math::RiceMath::OptimSmall::Error::LibraryNotFound;
our @ISA = qw(Math::RiceMath::OptimSmall::Error);

1;
__END__
=head1 NAME

Math::RiceMath::OptimSmall::Error - Typed C status and per-call error details

=head1 DESCRIPTION

Errors stringify to their message. Accessors return status, kind, kind_name,
field, reason, position and the numeric fields marked present by the C detail:
expected, found, index, expected_value and found_value. Absent fields are undef.
Subclasses are InvalidInput, NonFiniteValue, IterationLimit, NotPositiveDefinite,
NullPointer, Panic, UnknownError and LibraryNotFound. The throw method constructs
a typed exception; missing constructs a library lookup exception.

=cut
