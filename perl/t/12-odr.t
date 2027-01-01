#!/usr/bin/env perl
use 5.020;
use strict;
use warnings;
use Carp    qw(croak);
use English qw(-no_match_vars);
use Test2::V0;
use FindBin qw($Bin);
use Math::RiceMath::OptimSmall
    qw(odr_fit odr_fit_cov odr_fit_fd odr_fit_implicit odr_fixed odr_fit_model odr_work_len);

plan( skip_all => "repository replay data required" ) if !-f "$Bin/../../tests/data/odr.tsv";
open my $input, q{<}, "$Bin/../../tests/data/odr.tsv" or croak $OS_ERROR;
my %data;
while ( my $line = <$input> ) {
    next if $line =~ /\A\#/xms;
    chomp $line;
    my ( $case, $field, $values ) = split /\t/xms, $line;
    next if $case eq "case";
    $data{$case}{$field} = [ split /,/xms, $values ];
}
close $input or croak $OS_ERROR;

sub line_model {
    my ( $x, $b, $out ) = @_;
    croak "model argument count" if @_ != 3;
    $out->[0] = $b->[0] + $b->[1] * $x->[0];
    return;
}

sub line_deriv {
    my ( $x, $b, $g, $xd ) = @_;
    @{$g}  = ( 1, $x->[0] );
    @{$xd} = ( $b->[1] );
    return;
}

sub circle_model {
    my ( $x, $b, $out ) = @_;
    $out->[0] = ( $x->[0] - $b->[0] )**2 + ( $x->[1] - $b->[1] )**2 - $b->[2]**2;
    return;
}

sub circle_deriv {
    my ( $x, $b, $g, $xd ) = @_;
    @{$g}  = ( -2 * ( $x->[0] - $b->[0] ), -2 * ( $x->[1] - $b->[1] ), -2 * $b->[2] );
    @{$xd} = ( 2 * ( $x->[0] - $b->[0] ), 2 * ( $x->[1] - $b->[1] ) );
    return;
}

sub response_model {
    my ( $x, $b, $out ) = @_;
    @{$out} = ( $b->[0] + $b->[1] * $x->[0], $b->[0] + $b->[2] * $x->[0]**2 );
    return;
}

sub response_deriv {
    my ( $x, $b, $g, $xd ) = @_;
    @{$g}  = ( 1, $x->[0], 0, 1, 0, $x->[0]**2 );
    @{$xd} = ( $b->[1], 2 * $b->[2] * $x->[0] );
    return;
}

my $options = { xtol_abs => 1e-10, xtol_rel => 1e-10, ftol_abs => 1e-12, ftol_rel => 1e-12 };

sub replay {
    my ( $name, $case, $extra ) = @_;
    my $row = $data{$case};
    my $d   = $case =~ /\Ayork/xms ? $data{york} : $row;
    my ( $n, $m, $q ) = ( $d->{n}[0], $d->{m}[0], $d->{q}[0] // 1 );
    my @beta   = @{ $row->{start} };
    my @delta  = (0) x ( $n * $m );
    my @cov    = (0) x ( @beta * @beta );
    my $length = odr_work_len( $n, scalar @beta, $m, $q );
    ok $length > 0, "$name sizes work";
    my @work = (0) x $length;
    my @args = ( $n, $m, $q, $d->{x}, $d->{y} // [], $d->{sx}, $d->{sy} // [] );

    if ( $name eq "odr_fit_model" ) {
        @args = ( 0, $n, $d->{x}, $d->{y}, $d->{sx}, $d->{sy} );
    }
    elsif ( $name eq "odr_fit_cov" ) {
        my @errors;
        for my $i ( 0 .. ( $d->{cov} ? -1 : $n - 1 ) ) {
            push @errors, $d->{sx}[$i]**2, 0, 0, $d->{sy}[$i]**2;
        }
        splice @args, -2, 2, $d->{cov} // \@errors;
        unshift @args, $q == 2
            ? ( \&response_model, \&response_deriv )
            : ( \&line_model, \&line_deriv );
    }
    elsif ( $name eq "odr_fit_implicit" ) {
        unshift @args, \&circle_model, \&circle_deriv;
    }
    else {
        push @args, @{$extra} if $extra;
        unshift @args, \&line_deriv if $name ne "odr_fit_fd";
        unshift @args, \&line_model;
    }
    push @args, \@beta, \@delta, \@cov, $options, \@work;
    my $call = Math::RiceMath::OptimSmall->can($name);
    my $out  = $call->(@args);
    ok abs( $beta[$_] - $row->{beta}[$_] ) < 1e-5, "$name $case beta $_" for 0 .. $#beta;
    ok abs( $out->{s} - $row->{s}[0] ) < 1e-6,     "$name $case sum of squares";
    is $out->{beta},  \@beta,  "$name carries beta";
    is $out->{delta}, \@delta, "$name carries delta";
    is $out->{cov},   \@cov,   "$name carries covariance";

    if ( $row->{delta} ) {
        ok abs( $delta[$_] - $row->{delta}[$_] ) < 1e-5, "$name delta $_" for 0 .. $#delta;
    }
    my $free = @beta - ( $row->{fixed} ? grep {$_} @{ $row->{fixed} } : 0 );
    is $out->{dof}, $n * $q - $free, "$name degrees of freedom";
    ok abs( $out->{scale} - $out->{s} / $out->{dof} ) < 1e-10, "$name variance scale";
    ok $out->{stop} >= 0 && $out->{stop} <= 3,                 "$name stop reason";
    ok $out->{evaluations} > 0,                                "$name evaluation count";
    ok $cov[0] >= 0,                                           "$name covariance diagonal";
    return $out;
}

# Given oracle rows, when each explicit entry point fits, then parameters and S replay.
replay( $_, "york" ) for qw(odr_fit odr_fit_cov odr_fit_fd odr_fit_model);

# Given correlated multi-response errors, when fitting, then the independent oracle replays.
replay( "odr_fit_cov", "two_response" );

# Given fixed flags or a bound, when odr_fixed fits, then the constrained oracle replays.
replay( "odr_fixed", "york_fixed", [ $data{york_fixed}{fixed}, [], [] ] );
replay( "odr_fixed", "york_bound", [ [], [], $data{york_bound}{upper} ] );

# Given an implicit circle, when fitted, then its oracle parameters and S replay.
replay( "odr_fit_implicit", "circle" );

# Given larger data, when work is sized, then the buffer length grows.
ok odr_work_len( 20, 2, 1, 1 ) > odr_work_len( 10, 2, 1, 1 ), "work grows with point count";

# Given a short output, when fitting, then native validation reports its argument.
my $d = $data{york};
like dies {
    odr_fit(
        \&line_model, \&line_deriv, $d->{n}[0], 1, 1, $d->{x}, $d->{y}, $d->{sx}, $d->{sy},
        [ @{ $d->{start} } ],
        [],       [ (0) x 4 ],
        $options, [ (0) x odr_work_len( $d->{n}[0], 2, 1, 1 ) ]
    );
}, qr/delta/xms, "short delta rejected";

# Given a dying callback, when native fitting returns, then its exception is rethrown.
like dies {
    odr_fit_fd(
        sub { croak "ODR callback failed" }, $d->{n}[0],
        1,                                   1,
        $d->{x},                             $d->{y},
        $d->{sx},                            $d->{sy},
        [ @{ $d->{start} } ],                [ (0) x $d->{n}[0] ],
        [ (0) x 4 ],                         $options,
        [ (0) x odr_work_len( $d->{n}[0], 2, 1, 1 ) ]
    );
}, qr/ODR[ ]callback[ ]failed/xms, "callback exception preserved";

# Given a dying derivative, when fitting, then its exception survives the C boundary.
like dies {
    odr_fit(
        \&line_model,         sub { croak "derivative failed" },
        $d->{n}[0],           1,
        1,                    $d->{x},
        $d->{y},              $d->{sx},
        $d->{sy},             [ @{ $d->{start} } ],
        [ (0) x $d->{n}[0] ], [ (0) x 4 ],
        undef,                [ (0) x odr_work_len( $d->{n}[0], 2, 1, 1 ) ]
    );
}, qr/derivative[ ]failed/xms, "derivative exception preserved";

# Given earlier callback failures, when a new fit runs, then it replays without stale state.
replay( "odr_fit", "york" );

# Given an iteration limit, when fitting, then beta retains the best native point.
my @limited_beta  = @{ $d->{start} };
my $limited_error = dies {
    odr_fit_fd(
        \&line_model,   $d->{n}[0],
        1,              1,
        $d->{x},        $d->{y},
        $d->{sx},       $d->{sy},
        \@limited_beta, [ (0) x $d->{n}[0] ],
        [ (0) x 4 ], { max_iter => 1 },
        [ (0) x odr_work_len( $d->{n}[0], 2, 1, 1 ) ]
    );
};
isa_ok $limited_error, ["Math::RiceMath::OptimSmall::Error::IterationLimit"];
isnt \@limited_beta, $d->{start}, "iteration limit updates beta";

done_testing;
