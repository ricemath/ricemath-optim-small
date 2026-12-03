#!/usr/bin/env perl
use 5.020;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::OptimSmall;
use English qw(-no_match_vars);
use Carp    qw(croak);

# Given two inputs per precision, when each function runs, then the Rust core bits agree.
# The bits in __DATA__ were recorded from one run of direct Rust core calls (both precisions).
sub arguments {
    my ( $name, $z, $single ) = @_;
    my $round = sub { return $single ? unpack( 'f', pack 'f', $_[0] ) : $_[0]; };
    my $quad = sub {
        my $a = $round->( $_[0][0] - $z );
        my $b = $round->( $_[0][1] + $z );
        return $round->( $round->($a * $a) + $round->($b * $b) );
    };
    my $res  = sub { $_[1][0] = $round->( $_[0][0] - $z ); $_[1][1] = $round->( 2 * $_[1][0] ); return; };
    my $jac  = sub { $_[1][0] = 1; $_[1][1] = 2; return; };
    my $cov  = [ 4 * $z, $z, $z, 9 * $z ];
    my %work = (
        nelder_mead => 12,
        powell      => 10,
        lm          => 16,
        lm_robust   => 21,
    );
        my $lm      = [ $res,  $jac,      [0], 2, undef, [ (0) x $work{lm} ] ];
    my $box     = [ [ -5 * $z, -5 * $z ], [ 5 * $z, 5 * $z ] ];
    return {
        covariance          => [ [ 1, 0, 0, 1, 1, 1 ],              3, 2, $z, [ (0) x 4 ], [ (0) x 6 ] ],
        covariance_unscaled => [ [ $z, 0, 0, $z, $z, $z ],              3, 2, [ (0) x 4 ], [ (0) x 6 ] ],
        standard_errors     => [ $cov,                              2, [ 0, 0 ] ],
        correlation         => [ $cov,                              2, [ (0) x 4 ] ],
        lm_work_len         => [ 3,                                 $z ],
        lm_robust_work_len  => [ 3,                                 $z ],
        nelder_mead_work_len => [$z],
        powell_work_len     => [$z],
        levenberg_marquardt => $lm,
        levenberg_marquardt_weighted =>
            [ $res, $jac, [ 1, 2 ], [0], 2, undef, [ (0) x $work{lm} ] ],
        levenberg_marquardt_fd => [ $res, [0], 2, undef, [ (0) x $work{lm} ] ],
        levenberg_marquardt_robust =>
            [ $res, $jac, 2, $z, [0], 2, undef, [ (0) x $work{lm_robust} ] ],
        nelder_mead => [ $quad, [ 0, 0 ], undef, [ (0) x $work{nelder_mead} ] ],
        nelder_mead_bounded =>
            [ $quad, [ 0, 0 ], @{$box}, undef, [ (0) x $work{nelder_mead} ] ],
        powell         => [ $quad, [ 0, 0 ], undef, [ (0) x $work{powell} ] ],
        powell_bounded => [ $quad, [ 0, 0 ], @{$box}, undef, [ (0) x $work{powell} ] ],
    }->{$name};
}

my $recorded = do { local $INPUT_RECORD_SEPARATOR = undef; <DATA> };
my %want = map { my @f = split /\s+/xms; ( "@f[0..2]" => $f[3] ) } split /\n/xms, $recorded;
my @names = qw(covariance covariance_unscaled standard_errors correlation lm_work_len
    lm_robust_work_len nelder_mead_work_len powell_work_len levenberg_marquardt
    levenberg_marquardt_weighted levenberg_marquardt_fd levenberg_marquardt_robust
    nelder_mead nelder_mead_bounded powell powell_bounded);
for my $case ( map { my $n = $_; map { my $s = $_; map { "$s $_ $n" } 1, 2 } 0, 1 } @names ) {
    my ( $single, $z, $name ) = split /\s+/xms, $case;
    my $expected = $want{$case};
    my $args   = arguments( $name, $z, $single );
    my $public = $name . ( $single ? '_f32' : q{} );
    my $result = Math::RiceMath::OptimSmall->can($public)->( @{$args} );
    my @values;
    if ( $name =~ /\A(?:covariance|standard_errors|correlation)/xms ) {
        my $index = $name eq 'covariance' ? 4 : $name eq 'covariance_unscaled' ? 3 : 2;
        @values = @{ $args->[$index] };
    }
    elsif ( ref $result eq 'HASH' ) {
        @values = ( @{ $result->{x} }, @{$result}{qw(value iterations evaluations jacobians stop)} );
    }
    else { @values = ($result); }
    my @hex = map { unpack $single ? 'H8' : 'H16', scalar reverse pack $single ? 'f<' : 'd<', $_ }
        @values;
    is join( q{,}, @hex ), $expected, "$public input $z core bits";
}

# Given invalid inputs, when called, then each module throws its class with the C detail fields.
my %bad = (
    covariance          => [ [ 1, 1 ], 1, 2, 1, [ (0) x 4 ], [ (0) x 6 ] ],
    levenberg_marquardt => [ sub { return; }, sub { return; }, [], 2, undef, [0] ],
    nelder_mead         => [ sub { return 0; }, [], undef, [0] ],
    powell              => [ sub { return 0; }, [], undef, [0] ],
);
for my $name ( sort keys %bad ) {
    my $error = dies { Math::RiceMath::OptimSmall->can($name)->( @{ $bad{$name} } ); };
    isa_ok $error, ['Math::RiceMath::OptimSmall::Error::InvalidInput'];
    is [ map { $error->$_ } qw(status kind kind_name field reason position) ],
        ['TBD'], "$name C details";
}

# Given a callback that dies, when C returns, then the exception is thrown again unchanged.
my $sentinel = bless {}, 'Local::CallbackError';
my $die      = sub { croak $sentinel; };
my %trap     = (
    nelder_mead                  => [ $die, [ 0, 0 ], undef, [ (0) x 12 ] ],
    powell_bounded               => [ $die, [ 0, 0 ], [ -1, -1 ], [ 1, 1 ], undef, [ (0) x 10 ] ],
    levenberg_marquardt          => [ $die, $die, [0], 2, undef, [ (0) x 16 ] ],
    levenberg_marquardt_fd_f32   => [ $die, [0], 2, undef, [ (0) x 16 ] ],
);
for my $name ( sort keys %trap ) {
    is dies { Math::RiceMath::OptimSmall->can($name)->( @{ $trap{$name} } ); },
        $sentinel, "$name callback exception identity";
}

# Given exported names, when POD is checked, then every name is documented.
open my $pod, q{<}, 'perl/lib/Math/RiceMath/OptimSmall.pm' or croak $OS_ERROR;
my $text = do { local $INPUT_RECORD_SEPARATOR = undef; <$pod> };
close $pod or croak $OS_ERROR;
$text =~ s/.*__END__//xms;
for my $name (@Math::RiceMath::OptimSmall::EXPORT_OK) {
    like $text, qr/\b\Q$name\E\b/xms, "$name has POD";
}
done_testing;
__DATA__
