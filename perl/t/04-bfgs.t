#!/usr/bin/env perl
use 5.020;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use FindBin                    qw($Bin);
use Math::RiceMath::OptimSmall qw(bfgs bfgs_fd lbfgs bfgs_work_len bfgs_fd_work_len lbfgs_work_len);

plan( skip_all => 'repository checkout required' ) if !-e "$Bin/../../tests/data/bfgs.tsv";
plan( skip_all => 'native C library is not installed' )
    if !-e "$Bin/../../.git"
    && !defined $ENV{RICEMATH_OPTIMSMALL_LIB}
    && !defined $ENV{RICEMATH_OPTIM_SMALL_LIB}
    && !eval { Math::RiceMath::OptimSmall::FFI::find_library(); };

# The quadratic of the generator: A_ii = 10 + i, A_ij = 1/(1 + |i - j|), b_i = (-1)^i (i + 1)/3.
sub quad {
    my ( $v, $g )     = @_;
    my ( $n, $value ) = ( scalar @{$v}, 0 );
    for my $i ( 0 .. $n - 1 ) {
        my $ax = 0;
        $ax += ( $i == $_ ? 10 + $i : 1 / ( 1 + abs $i - $_ ) ) * $v->[$_] for 0 .. $n - 1;
        my $b = ( $i % 2 ? -1 : 1 ) * ( $i + 1 ) / 3;
        $g->[$i] = $ax - $b if $g;
        $value += $v->[$i] * ( 0.5 * $ax - $b );
    }
    return $value;
}

open my $fh, '<', "$Bin/../../tests/data/bfgs.tsv" or croak "tests/data/bfgs.tsv: $!";
my @rows = grep { $_->[1] eq 'quadratic' } map { [ split /\t/xms ] } grep { !/\A\#/xms } <$fh>;
shift @rows if $rows[0][0] eq 'function';
close $fh;

# Given the reference minimizers, when bfgs and lbfgs run, then each entry is within 1e-9.
for my $row (@rows) {
    my ( $n, @want ) = ( $row->[2], split /,/xms, $row->[3] );
    my ( @x, @y )    = ( (0) x $n );
    @y = @x;
    my $m = bfgs(
        \&quad, \@x,
        { gtol => 1e-11, xtol_abs => 0, xtol_rel => 0, ftol_abs => 0, ftol_rel => 0 },
        [ (0) x bfgs_work_len($n) ]
    );
    is( $m->{stop}, 1, "bfgs stop n=$n" );
    lbfgs(
        \&quad, \@y, 40,
        { gtol => 1e-11, xtol_abs => 0, xtol_rel => 0, ftol_abs => 0, ftol_rel => 0 },
        [ (0) x lbfgs_work_len( $n, 40 ) ]
    );
    for my $i ( 0 .. $n - 1 ) {
        ok( abs( $x[$i] - $want[$i] ) < 1e-9, "bfgs n=$n i=$i" );
        ok( abs( $y[$i] - $want[$i] ) < 1e-9, "lbfgs n=$n i=$i" );
    }
    next if $n != 5;
    my @z  = (0) x $n;
    my $fd = bfgs_fd(
        sub { quad( $_[0] ) },
        \@z,
        { gtol => 1e-6, xtol_abs => 0, xtol_rel => 0, ftol_abs => 0, ftol_rel => 0 },
        [ (0) x bfgs_fd_work_len($n) ]
    );
    ok( abs( $z[$_] - $want[$_] ) < 1e-6, "bfgs_fd i=$_" ) for 0 .. $n - 1;
    is( $fd->{evaluations}, $fd->{jacobians} * 11, 'bfgs_fd counts' );
}

# Given an empty x, when bfgs runs, then it throws an error object.
ok( dies { bfgs( \&quad, [], undef, [ (0) x 8 ] ) }, 'empty x throws' );

# Given a dying callback, when lbfgs runs, then the callback error comes back unchanged.
like(
    dies {
        lbfgs( sub { die "boom\n" }, [1], 3, undef, [ (0) x lbfgs_work_len( 1, 3 ) ] )
    },
    qr/boom/xms,
    'callback error'
);

done_testing;
