#!/usr/bin/env perl
use 5.020;
use strict;
use warnings;
use Test2::V0;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Replay;

my ( $rows, $end ) = Replay::load_rows();
my ( %seen, @differences );
my $number = 0;
for my $row ( @{$rows} ) {
    ++$number;
    $seen{"$row->[0] $row->[1]"}++;
    my $difference = Replay::compare_call($row);
    push @differences, "row $number @{$row}[0..2]: $difference"
        if defined $difference;
}
note $_ for @differences[ 0 .. ( @differences < 10 ? $#differences : 9 ) ];
note scalar( @{$rows} ) . " replayed lines; " . scalar(@differences) . ' differences';
is scalar @differences, 0,    'Given Rust rows, when replayed, then status, bits and field agree';
is scalar @{$rows},     $end, 'Given rows, when counted, then R count equals END';
for my $precision (qw(f32 f64)) {
    for my $id ( Replay::function_ids() ) {
        ok $seen{"$precision $id"}, "$precision function $id has a line";
    }
}
{
    local $ENV{RICEMATH_OPTIM_SMALL_RESULTS} = undef;
    delete $ENV{RICEMATH_OPTIM_SMALL_RESULTS};
    like dies { Replay::load_rows(); }, qr/RICEMATH_OPTIM_SMALL_RESULTS/xms,
        'Given unset results variable, when loaded, then failure names the variable';
}
done_testing;
