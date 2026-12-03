use 5.020;
use strict;
use warnings;

package Math::RiceMath::OptimSmall::FFI::Options;
use FFI::Platypus::Record;
record_layout_1(
    'double' => 'xtol_abs',
    'double' => 'xtol_rel',
    'double' => 'ftol_abs',
    'double' => 'ftol_rel',
    'double' => 'gtol',
    'uint32' => 'max_iter',
    'uint32' => 'max_evals'
);

package Math::RiceMath::OptimSmall::FFI::Scalar;
use FFI::Platypus::Record;
record_layout_1(
    'double' => 'x',
    'double' => 'value',
    'double' => 'lo',
    'double' => 'hi',
    'uint32' => 'iterations',
    'uint32' => 'evaluations',
    'sint32' => 'stop'
);

package Math::RiceMath::OptimSmall::FFI::Bracket;
use FFI::Platypus::Record;
record_layout_1(
    'double' => 'a',
    'double' => 'b',
    'double' => 'c',
    'double' => 'fa',
    'double' => 'fb',
    'double' => 'fc',
    'uint32' => 'evaluations'
);

package Math::RiceMath::OptimSmall::FFI::OptionsF32;
use FFI::Platypus::Record;
record_layout_1(
    'float'  => 'xtol_abs',
    'float'  => 'xtol_rel',
    'float'  => 'ftol_abs',
    'float'  => 'ftol_rel',
    'float'  => 'gtol',
    'uint32' => 'max_iter',
    'uint32' => 'max_evals'
);

package Math::RiceMath::OptimSmall::FFI::ScalarF32;
use FFI::Platypus::Record;
record_layout_1(
    'float'  => 'x',
    'float'  => 'value',
    'float'  => 'lo',
    'float'  => 'hi',
    'uint32' => 'iterations',
    'uint32' => 'evaluations',
    'sint32' => 'stop'
);

package Math::RiceMath::OptimSmall::FFI::BracketF32;
use FFI::Platypus::Record;
record_layout_1(
    'float'  => 'a',
    'float'  => 'b',
    'float'  => 'c',
    'float'  => 'fa',
    'float'  => 'fb',
    'float'  => 'fc',
    'uint32' => 'evaluations'
);

package Math::RiceMath::OptimSmall::FFI::Detail;
use FFI::Platypus::Record;
record_layout_1(
    'sint32'      => 'code',
    'uint32'      => 'set',
    'uint64'      => 'expected',
    'uint64'      => 'found',
    'uint64'      => 'index',
    'double'      => 'expected_value',
    'double'      => 'found_value',
    'string(32)'  => 'field',
    'string(128)' => 'reason'
);

package Math::RiceMath::OptimSmall::FFI;
use FFI::Platypus;
use FFI::Platypus::Buffer qw(scalar_to_pointer buffer_to_scalar);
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

sub record {
    my ( $name, $single ) = @_;
    return __PACKAGE__ . q{::} . $name . ( $single ? 'F32' : q{} );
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
    my ( $exception, $failed );
    my $detail = Math::RiceMath::OptimSmall::FFI::Detail->new;
    my $output = $result =~ /\A(?:Scalar|Bracket)\z/xms ? record( $result, $single )->new : undef;

    for my $token ( split /\s+/xms, $layout ) {
        my ( $key, $type, $value ) = ( $token, 'opaque', undef );
        if ( $token =~ /\A[123]\z/xms ) {
            my %signature = (
                1 => "($t,opaque)->$t",
                2 => "(opaque,size_t,opaque)->$t",
                3 => '(opaque,size_t,opaque,size_t,opaque)->void'
            );
            $type  = $signature{$token};
            $value = $native->closure(
                sub {
                    my ( $ptr, $n, $out, $len ) = @_;
                    my $r      = [ ( 0 + 'NaN' ) x ( $len // 0 ) ];
                    my $answer = 0 + 'NaN';
                    if ( !$failed ) {
                        my $ok = eval {
                            my $input
                                = $token eq '1'
                                ? $ptr
                                : $native->cast( 'opaque', "$t\[$n\]", $ptr );
                            $answer
                                = $token eq '3' ? $values{f}->( $input, $r ) : $values{f}->($input);
                            1;
                        };
                        if ( !$ok ) { $exception = $EVAL_ERROR; $failed = 1; }
                    }
                    if ( $token eq '3' ) {
                        $r = [ ( 0 + 'NaN' ) x $len ] if $failed;
                        my $bytes = pack $pack, @{$r};
                        memcpy( $out, scalar_to_pointer($bytes), length $bytes );
                    }
                    return $failed ? 0 + 'NaN' : $answer;
                }
            );
            push @keep, $value;
        }
        elsif ( $token eq 'options' ) {
            my $class = record( 'Options', $single );
            $value = $class->new;
            $native->function( 'rm_optimsmall_options_default' . ( $single ? '_f32' : q{} ),
                [ "record($class)*", 'record(Math::RiceMath::OptimSmall::FFI::Detail)*' ],
                'sint32' )->call( $value, $detail );
            for my $field ( keys %{ $values{options} // {} } ) {
                $value->$field( $values{options}{$field} );
            }
            $type = "record($class)*";
        }
        elsif ( $token eq 'res' ) {
            $value = $output;
            $type  = 'record(' . ref($output) . ')*';
        }
        elsif ( $token =~ /\A[+#]([a-z0-9_]+)\z/xms ) {
            $key = $1;
            if ( substr( $token, 0, 1 ) eq '#' ) { $type = 'size_t'; $value = @{ $values{$key} }; }
            else {
                $buffers{$key} = pack $pack, @{ $values{$key} };
                $buffers{$key} .= pack $pack, 0 if !length $buffers{$key};
                $arrays{$key} = $values{$key};
                $value = scalar_to_pointer( $buffers{$key} );
            }
        }
        elsif ( $token eq 'val' || $token eq 'evals' ) {
            $buffers{$key} = $token eq 'val' ? pack( $pack, 0 ) : pack( 'L', 0 );
            $value = scalar_to_pointer( $buffers{$key} );
        }
        elsif ( $token ne 'ctx' ) {
            $value = $values{$key};
            $type  = $key eq 'n' ? 'size_t' : $t;
        }
        push @args,  $value;
        push @types, $type;
    }
    my $status = $native->function( 'rm_optimsmall_' . $name . ( $single ? '_f32' : q{} ),
        [ @types, 'record(Math::RiceMath::OptimSmall::FFI::Detail)*' ], 'sint32' )
        ->call( @args, $detail );
    for my $key ( keys %arrays ) {
        @{ $arrays{$key} } = ( unpack $pack, $buffers{$key} )[ 0 .. $#{ $arrays{$key} } ];
    }
    die $exception                                               if $failed;
    Math::RiceMath::OptimSmall::Error->throw( $status, $detail ) if $status;
    return { map { $_ => $output->$_ }
            $result eq 'Scalar'
        ? qw(x value lo hi iterations evaluations stop)
        : qw(a b c fa fb fc evaluations) }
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
