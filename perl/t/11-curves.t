#!/usr/bin/env perl
use 5.020;
use strict;
use warnings;
use Test2::V0;
use English qw(-no_match_vars);
use FindBin qw($Bin);
use Carp    qw(croak);
use lib "$Bin/../lib";
use Math::RiceMath::OptimSmall qw(
    curve_work_len curve_value curve_gradient curve_start curve_fit curve_covariance
    curve_value_u curve_inverse curve_inverse_u curve_half_response curve_half_response_u
    curve_value_f32 curve_inverse_f32
);

# Replays tests/data/calibration_curves.tsv in place, with the tolerances of the Rust test.
plan( skip_all => 'repository checkout required' ) if !-e "$Bin/../../.git";
my %code = ( logistic4 => 0, logistic5 => 1, michaelis_menten => 2 );

sub rows {
    my ($kind) = @_;
    open my $handle, q{<}, "$Bin/../../tests/data/calibration_curves.tsv"
        or croak "Cannot open the reference file: $OS_ERROR";
    my @lines = <$handle>;
    close $handle or croak "Cannot close the reference file: $OS_ERROR";
    my @rows;
    for my $line (@lines) {
        chomp $line;
        next if $line =~ /\A\#/xms;
        my @cell = split /\t/xms, $line, -1;
        next if $cell[0] ne $kind;
        push @rows, [ $code{ $cell[1] }, map { [ split /,/xms ] } @cell[ 2 .. 8 ] ];
    }
    return @rows;
}

sub near {
    my ( $got, $want, $rel, $floor ) = @_;
    return abs( $got - $want ) <= $rel * abs $want + ( $floor // 0 );
}

my ( $bad, $count ) = ( 0, 0 );
for my $r ( rows('value') ) {
    my ( $curve, $p, $x, undef, undef, undef, undef, $e ) = @{$r};
    my @g = (0) x @{$p};
    my $f = curve_gradient( $curve, $p, $x->[0], \@g );
    $count++;
    $bad++ if !near( curve_value( $curve, $p, $x->[0] ), $e->[0], 1e-13, 1e-14 );
    $bad++ if !near( $f,                                 $e->[0], 1e-13, 1e-14 );
}
is $count, 24, 'Given the value rows, when counted, then there are 24';
is $bad,   0,  'Given the value rows, when replayed, then values agree';

$bad = 0;
for my $r ( rows('inverse') ) {
    $bad++ if !near( curve_inverse( $r->[0], $r->[1], $r->[3][0] ), $r->[7][0], 1e-9 );
}
for my $r ( rows('value_u') ) {
    my ( $v, $sd ) = @{ curve_value_u( $r->[0], $r->[1], $r->[5], $r->[2][0] ) };
    $bad++ if !near( $v, $r->[7][0], 1e-13, 1e-14 ) || !near( $sd, $r->[7][1], 1e-9, 1e-14 );
}
for my $r ( rows('inverse_u') ) {
    my ( $v, $sd )
        = @{ curve_inverse_u( $r->[0], $r->[1], $r->[5], $r->[3][0], $r->[6][0] ) };
    $bad++ if !near( $v, $r->[7][0], 1e-9 ) || !near( $sd, $r->[7][1], 1e-7 );
}
for my $r ( rows('half') ) {
    $bad++ if !near( curve_half_response( $r->[0], $r->[1] ), $r->[7][0], 1e-10 );
}
for my $r ( rows('half_u') ) {
    my ( $v, $sd ) = @{ curve_half_response_u( $r->[0], $r->[1], $r->[5] ) };
    $bad++ if !near( $v, $r->[7][0], 1e-10 ) || !near( $sd, $r->[7][1], 1e-7 );
}
is $bad, 0, 'Given the reference rows, when replayed, then results agree';

$bad = 0;
for my $r ( rows('fit_exact') ) {
    my ( $curve, $p0, $x, $y, $w, undef, undef, $e ) = @{$r};
    my @p = (0) x @{$p0};
    curve_start( $curve, $x, $y, \@p );
    my @work = (0) x curve_work_len( $curve, scalar @{$x} );
    curve_fit( $curve, $x, $y, $w, \@p, { xtol_abs => 1e-13, xtol_rel => 1e-13 }, \@work );
    $bad += grep { !near( $p[$_], $e->[$_], 1e-6, 1e-6 ) } 0 .. $#p;
}
is $bad, 0, 'Given exact data, when fitted, then the parameters agree';

my @p4  = ( 0.05, 1.3, 0.9, 3.2 );
my $y32 = curve_value_f32( 0, \@p4, 1.5 );
ok near( curve_inverse_f32( 0, \@p4, $y32 ), 1.5, 1e-3 ), 'f32 round trip';
ok dies { curve_value( 9, \@p4, 1.0 ) }, 'Given curve code 9, when called, then it dies';

# Given the example of docs/perl.md, when its values run, then the printed lines match the page.
sub check_page_example {
    my $y     = curve_value( 0, \@p4, 1.5 );
    my @lines = (
        sprintf( 'curve_value: %.6f',         $y ),
        sprintf( 'curve_inverse: %.6f',       curve_inverse( 0, \@p4, $y ) ),
        sprintf( 'curve_half_response: %.6f', curve_half_response( 0, \@p4 ) ),
    );
    open my $doc, q{<}, "$Bin/../../docs/perl.md" or croak "Cannot open docs/perl.md: $OS_ERROR";
    my $text = do { local $INPUT_RECORD_SEPARATOR = undef; <$doc> };
    close $doc or croak "Cannot close docs/perl.md: $OS_ERROR";
    my ($shown) = $text =~ /Printed\ result:\n\n```output\n(curve_value:.*?)```/xms;
    is $shown, join( "\n", @lines ) . "\n", 'the page shows the printed lines of the example';
    return;
}
check_page_example();
done_testing;
