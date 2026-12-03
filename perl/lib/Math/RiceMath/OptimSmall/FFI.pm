package Math::RiceMath::OptimSmall::FFI;
use 5.020;
use strict;
use warnings;
## no critic (Modules::ProhibitMultiplePackages) -- C records need separate layout classes.
sub typed_field {
    my ( $type, $field ) = @_;
    my ( $t, $key ) = split /:/xms, $field;
    return ( $t eq 't' ? $type : $t, $key );
}

sub layout {
    my ( $type, $schema ) = @_;
    return map { typed_field( $type, $_ ) } split /\s+/xms, $schema;
}

package Math::RiceMath::OptimSmall::FFI::Options;
use FFI::Platypus::Record;
record_layout_1(
    Math::RiceMath::OptimSmall::FFI::layout(
        'double',
        't:xtol_abs t:xtol_rel t:ftol_abs t:ftol_rel t:gtol uint32:max_iter uint32:max_evals'
    )
);

package Math::RiceMath::OptimSmall::FFI::Scalar;
use FFI::Platypus::Record;
record_layout_1(
    Math::RiceMath::OptimSmall::FFI::layout(
        'double', 't:x t:value t:lo t:hi uint32:iterations uint32:evaluations sint32:stop'
    )
);

package Math::RiceMath::OptimSmall::FFI::Bracket;
use FFI::Platypus::Record;
record_layout_1(
    Math::RiceMath::OptimSmall::FFI::layout(
        'double', 't:a t:b t:c t:fa t:fb t:fc uint32:evaluations'
    )
);

package Math::RiceMath::OptimSmall::FFI::Detail;
use FFI::Platypus::Record;
record_layout_1(
    Math::RiceMath::OptimSmall::FFI::layout(
        'double',
        'sint32:code uint32:set uint64:expected uint64:found uint64:index double:expected_value double:found_value string(32):field string(128):reason'
    )
);

package Math::RiceMath::OptimSmall::FFI::OptionsF32;
use FFI::Platypus::Record;
record_layout_1(
    Math::RiceMath::OptimSmall::FFI::layout(
        'float',
        't:xtol_abs t:xtol_rel t:ftol_abs t:ftol_rel t:gtol uint32:max_iter uint32:max_evals'
    )
);

package Math::RiceMath::OptimSmall::FFI::ScalarF32;
use FFI::Platypus::Record;
record_layout_1(
    Math::RiceMath::OptimSmall::FFI::layout(
        'float', 't:x t:value t:lo t:hi uint32:iterations uint32:evaluations sint32:stop'
    )
);

package Math::RiceMath::OptimSmall::FFI::BracketF32;
use FFI::Platypus::Record;
record_layout_1(
    Math::RiceMath::OptimSmall::FFI::layout(
        'float', 't:a t:b t:c t:fa t:fb t:fc uint32:evaluations'
    )
);

package Math::RiceMath::OptimSmall::FFI;
use FFI::Platypus;
use FFI::Platypus::Buffer qw(scalar_to_pointer);
use FFI::Platypus::Memory qw(memcpy);
use File::Basename        qw(dirname);
use File::Spec;
use Math::RiceMath::OptimSmall::Error;
use Carp    qw(croak);
use English qw(-no_match_vars);
my $ffi;

sub library {
    return $ffi if $ffi;
    my $root     = dirname( dirname( dirname( dirname( dirname( dirname(__FILE__) ) ) ) ) );
    my $fallback = File::Spec->rel2abs( "$root/target/release/libricemath_optim_small_capi."
            . ( $OSNAME eq 'darwin' ? 'dylib' : 'so' ) );
    my $path = $ENV{RICEMATH_OPTIM_SMALL_LIB} // $fallback;
    Math::RiceMath::OptimSmall::Error->missing(
        "C library not found: RICEMATH_OPTIM_SMALL_LIB ($path); repository default ($fallback)")
        if !-f $path;
    my $loaded = FFI::Platypus->new( api => 2 );
    $loaded->lib($path);
    $ffi = $loaded;
    return $ffi;
}

sub record_class {
    my ( $name, $single ) = @_;
    return __PACKAGE__ . q{::} . $name . ( $single ? 'F32' : q{} );
}

sub callback {
    my ( $token,  $function, $state ) = @_;
    my ( $native, $t,        $pack )  = @{$state}{qw(native t pack)};
    return $native->closure(
        sub {
            my ( $ptr, $n, $out, $len ) = @_;
            my $r      = [ ( 0 + 'NaN' ) x ( $len // 0 ) ];
            my $answer = 0 + 'NaN';
            if ( !$state->{failed} ) {
                my $ok = eval {
                    my $input
                        = $token eq '1'
                        ? $ptr
                        : $native->cast( 'opaque', "$t\[$n\]", $ptr );
                    $answer = $token eq '3' ? $function->( $input, $r ) : $function->($input);
                    if ( $token eq '3' ) {
                        @{$r} = map { defined $r->[$_] ? 0 + $r->[$_] : 0 + 'NaN' } 0 .. $len - 1;
                    }
                    else { $answer = 0 + $answer; }
                    1;
                };
                if ( !$ok ) { $state->{exception} = $EVAL_ERROR; $state->{failed} = 1; }
            }
            if ( $token eq '3' ) {
                $r = [ ( 0 + 'NaN' ) x $len ] if $state->{failed};
                my $bytes = pack $pack, @{$r};
                memcpy( $out, scalar_to_pointer($bytes), length $bytes );
            }
            return $state->{failed} ? 0 + 'NaN' : $answer;
        }
    );
}

sub argument {
    my ( $token, $state ) = @_;
    my ( $values, $single, $detail, $t, $native ) = @{$state}{qw(values single detail t native)};
    if ( $token =~ /\A[123]\z/xms ) {
        my %signature = (
            1 => "($t,opaque)->$t",
            2 => "(opaque,size_t,opaque)->$t",
            3 => '(opaque,size_t,opaque,size_t,opaque)->void'
        );
        return ( $signature{$token}, callback( $token, $values->{f}, $state ) );
    }
    if ( $token eq 'options' ) {
        my $class   = record_class( 'Options', $single );
        my $options = $class->new;
        $native->function( 'rm_optimsmall_options_default' . ( $single ? '_f32' : q{} ),
            [ "record($class)*", 'record(Math::RiceMath::OptimSmall::FFI::Detail)*' ], 'sint32' )
            ->call( $options, $detail );
        for my $field ( keys %{ $values->{options} // {} } ) {
            $options->$field( $values->{options}{$field} );
        }
        return ( "record($class)*", $options );
    }
    return ( 'record(' . ref( $state->{output} ) . ')*', $state->{output} ) if $token eq 'res';
    if ( $token =~ /\A([+#])([a-z0-9_]+)\z/xms ) {
        my ( $mode, $key ) = ( $1, $2 );
        my $array = $values->{$key};
        return ( 'size_t', scalar @{$array} ) if $mode eq '#';
        return ( "$t\[\]", @{$array} ? $array : [0] );
    }
    return ( "$t*",     \$state->{val} )   if $token eq 'val';
    return ( 'uint32*', \$state->{evals} ) if $token eq 'evals';
    return ( 'opaque',  undef )            if $token eq 'ctx';
    return ( $token eq 'n' ? 'size_t' : $t, $values->{$token} );
}

sub invoke {
    my ( $row, $single, @values ) = @_;
    my ( $name, $params, $layout, $result ) = @{$row};
    my @names = split /\s+/xms, $params;
    push @values, undef if @values == @names - 1 && $names[-1] eq 'options';
    croak "$name expects $params" if @values != @names;
    my %values;
    @values{@names} = @values;
    my $state = {
        values => \%values,
        single => $single,
        native => library(),
        detail => Math::RiceMath::OptimSmall::FFI::Detail->new,
        t      => $single ? 'float' : 'double',
        pack   => $single ? 'f*'    : 'd*',
        val    => 0,
        evals  => 0
    };
    my $output
        = $result =~ /\A(?:Scalar|Bracket)\z/xms ? record_class( $result, $single )->new : undef;
    $state->{output} = $output;
    my ( @types, @args );

    for my $token ( split /\s+/xms, $layout ) {
        my ( $type, $value ) = argument( $token, $state );
        push @types, $type;
        push @args,  $value;
    }
    my $status = $state->{native}->function( 'rm_optimsmall_' . $name . ( $single ? '_f32' : q{} ),
        [ @types, 'record(Math::RiceMath::OptimSmall::FFI::Detail)*' ], 'sint32' )
        ->call( @args, $state->{detail} );
    croak $state->{exception}                                             if $state->{failed};
    Math::RiceMath::OptimSmall::Error->throw( $status, $state->{detail} ) if $status;
    return { map { $_ => $output->$_ }
            $result eq 'Scalar'
        ? qw(x value lo hi iterations evaluations stop)
        : qw(a b c fa fb fc evaluations) }
        if $output;
    return { value => $state->{val}, evaluations => $state->{evals} } if $result eq 'derivative';
    return $state->{val}                                              if $result eq 'value';
    return $state->{evals}                                            if $result eq 'count';
    return;
}
1;
__END__
=head1 NAME

Math::RiceMath::OptimSmall::FFI - Internal C library loader, records and call marshalling

=head1 DESCRIPTION

Loads RICEMATH_OPTIM_SMALL_LIB, or the repository target/release shared library.
Every invocation owns its records, buffers and callback exception state.

=cut
