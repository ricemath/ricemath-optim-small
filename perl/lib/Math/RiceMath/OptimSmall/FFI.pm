package Math::RiceMath::OptimSmall::FFI;
use 5.020;
use strict;
use warnings;
## no critic (Modules::ProhibitMultiplePackages) -- C records need separate layout classes.
sub layout {
    my ( $type, $schema ) = @_;
    return map { my ( $t, $key ) = split /:/xms, $_; ( $t eq 't' ? $type : $t, $key ) }
        split /\s+/xms, $schema;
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
    my ( $values, $buffers, $arrays, $keep, $output, $single, $detail )
        = @{$state}{qw(values buffers arrays keep output single detail)};
    my $native = library();
    my $t      = $single ? 'float' : 'double';
    my $pack   = $single ? 'f*'    : 'd*';
    my ( $key, $type, $value ) = ( $token, 'opaque', undef );
    if ( $token =~ /\A[123]\z/xms ) {
        my %signature = (
            1 => "($t,opaque)->$t",
            2 => "(opaque,size_t,opaque)->$t",
            3 => '(opaque,size_t,opaque,size_t,opaque)->void'
        );
        $type  = $signature{$token};
        $value = callback( $token, $values->{f}, $state );
        push @{$keep}, $value;
        return ( $type, $value );
    }
    if ( $token eq 'options' ) {
        my $class = record_class( 'Options', $single );
        $value = $class->new;
        $native->function( 'rm_optimsmall_options_default' . ( $single ? '_f32' : q{} ),
            [ "record($class)*", 'record(Math::RiceMath::OptimSmall::FFI::Detail)*' ], 'sint32' )
            ->call( $value, $detail );
        for my $field ( keys %{ $values->{options} // {} } ) {
            $value->$field( $values->{options}{$field} );
        }
        $type = "record($class)*";
        return ( $type, $value );
    }
    if ( $token eq 'res' ) {
        $value = $output;
        $type  = 'record(' . ref($output) . ')*';
        return ( $type, $value );
    }
    if ( $token =~ /\A[+#]([a-z0-9_]+)\z/xms ) {
        $key = $1;
        if ( substr( $token, 0, 1 ) eq '#' ) { $type = 'size_t'; $value = @{ $values->{$key} }; }
        else {
            $buffers->{$key} = pack $pack, @{ $values->{$key} };
            $buffers->{$key} .= pack $pack, 0 if !length $buffers->{$key};
            $arrays->{$key} = $values->{$key};
            $value = scalar_to_pointer( $buffers->{$key} );
        }
        return ( $type, $value );
    }
    if ( $token eq 'val' || $token eq 'evals' ) {
        $buffers->{$key} = $token eq 'val' ? pack( $pack, 0 ) : pack( 'L', 0 );
        $value = scalar_to_pointer( $buffers->{$key} );
        return ( $type, $value );
    }
    if ( $token ne 'ctx' ) {
        $value = $values->{$key};
        $type  = $key eq 'n' ? 'size_t' : $t;
    }

    return ( $type, $value );
}

sub invoke {
    my ( $row, $single, @values ) = @_;
    my ( $name, $params, $layout, $result ) = @{$row};
    my @names = split /\s+/xms, $params;
    push @values, undef if @values == @names - 1 && $names[-1] eq 'options';
    croak "$name expects $params" if @values != @names;
    my %values;
    @values{@names} = @values;
    my $native = library();
    my $t      = $single ? 'float' : 'double';
    my $pack   = $single ? 'f*'    : 'd*';
    my ( @args, @types, %buffers, %arrays, @keep );
    my $state  = {};
    my $detail = Math::RiceMath::OptimSmall::FFI::Detail->new;
    my $output
        = $result =~ /\A(?:Scalar|Bracket)\z/xms ? record_class( $result, $single )->new : undef;

    @{$state}{qw(values buffers arrays keep output single detail native t pack)}
        = ( \%values, \%buffers, \%arrays, \@keep, $output, $single, $detail, $native, $t, $pack );
    for my $token ( split /\s+/xms, $layout ) {
        my ( $type, $value ) = argument( $token, $state );
        push @types, $type;
        push @args,  $value;
    }
    my $status = $native->function( 'rm_optimsmall_' . $name . ( $single ? '_f32' : q{} ),
        [ @types, 'record(Math::RiceMath::OptimSmall::FFI::Detail)*' ], 'sint32' )
        ->call( @args, $detail );
    for my $key ( keys %arrays ) {
        @{ $arrays{$key} } = ( unpack $pack, $buffers{$key} )[ 0 .. $#{ $arrays{$key} } ];
    }
    croak $state->{exception}                                    if $state->{failed};
    Math::RiceMath::OptimSmall::Error->throw( $status, $detail ) if $status;
    return {
        map { $_ => $output->$_ }
            $result eq 'Scalar'
        ? qw(x value lo hi iterations evaluations stop)
        : qw(a b c fa fb fc evaluations)
        }
        if $output;
    my $value = unpack $pack, $buffers{val} // q{};
    my $count = unpack 'L', $buffers{evals} // q{};
    return { value => $value, evaluations => $count } if $result eq 'derivative';
    return $value                                     if $result eq 'value';
    return $count                                     if $result eq 'count';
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
