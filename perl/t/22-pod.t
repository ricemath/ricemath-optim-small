#!/usr/bin/env perl
use 5.020;
use strict;
use warnings;
use Test2::V0;
use English    qw(-no_match_vars);
use FindBin    qw($Bin);
use Cwd        qw(abs_path);
use File::Find qw(find);
use Pod::Checker;
use Carp qw(croak);
use Math::RiceMath::OptimSmall;

my $dist = abs_path("$Bin/..");
my $lib  = "$dist/lib";

sub slurp {
    my ($path) = @_;
    open my $handle, q{<}, $path or croak "Cannot open $path: $OS_ERROR";
    local $INPUT_RECORD_SEPARATOR = undef;
    my $text = <$handle>;
    close $handle or croak "Cannot close $path: $OS_ERROR";
    return $text;
}

# Given every module, when Pod::Checker parses it, then no errors or warnings occur.
my @modules;
find(
    {   wanted => sub {
            push @modules, $File::Find::name if -f && /[.]pm\z/xms;
            return;
        },
        no_chdir => 1,
    },
    $lib
);
ok scalar @modules, 'distribution contains Perl modules';
for my $path ( sort @modules ) {
    my $diagnostics = q{};
    open my $report, q{>}, \$diagnostics or croak "Cannot open POD report: $OS_ERROR";
    my $checker = Pod::Checker->new( -warnings => 2 );
    $checker->parse_from_file( $path, $report );
    close $report or croak "Cannot close POD report: $OS_ERROR";
    is $checker->num_errors,   0, "$path has no POD errors"   or diag $diagnostics;
    is $checker->num_warnings, 0, "$path has no POD warnings" or diag $diagnostics;
}
my $text = slurp("$lib/Math/RiceMath/OptimSmall.pm");
my ($pod) = $text =~ /^__END__\n(.*)\z/xms;
$pod //= q{};
my @required = (
    'NAME',                      'VERSION',  'SYNOPSIS',  'DESCRIPTION',
    'INSTALLATION',              'EXPORTS',  'FUNCTIONS', 'ERRORS',
    'NUMBER TYPES AND ACCURACY', 'SEE ALSO', 'SUPPORT',   'AUTHOR',
    'COPYRIGHT AND LICENSE'
);

# Given public POD, when headings are read, then all 13 sections occur in order.
my @headings = $pod =~ /^=head1[ ]([^\n]+)$/xmsg;
is \@headings, \@required, 'standard CPAN sections occur in order';
like $pod, qr{https://justanyone[.]com}xms, 'POD links to the author home page';

# Given exports, when function sections are read, then each has real documentation.
for my $name (@Math::RiceMath::OptimSmall::EXPORT_OK) {
    my ($body) = $pod =~ /^=head2[ ]\Q$name\E\n(.*?)(?=^=head[12]|^=cut|\z)/xms;
    ok defined $body && $body =~ /\w/xms, "$name has a non-empty head2 section";
}

# Given the SYNOPSIS, when extracted, then it is a complete numerical example.
my ($synopsis) = $pod =~ /^=head1[ ]SYNOPSIS\n(.*?)(?=^=head1|\z)/xms;
my $code = q{};
for my $line ( split /\n/xms, $synopsis // q{} ) {
    next if $line !~ s/^[ ]{4}//xms;
    $code .= "$line\n";
}
like $code, qr/use[ ]strict;/xms,                            'SYNOPSIS enables strict';
like $code, qr/use[ ]warnings;/xms,                          'SYNOPSIS enables warnings';
like $code, qr/use[ ]Math::RiceMath::OptimSmall[ ]qw[(]/xms, 'SYNOPSIS imports functions';
unlike $code, qr/\$ (?: Math::RiceMath::OptimSmall:: )? VERSION\b/xms,
    'SYNOPSIS does not just print VERSION';
my @calls = grep { $code =~ /\b\Q$_\E\s*[(]/xms } @Math::RiceMath::OptimSmall::EXPORT_OK;
ok @calls >= 2, 'SYNOPSIS calls representative functions';

# Given an available native library, when SYNOPSIS runs, then it prints results.
my $native   = eval { Math::RiceMath::OptimSmall::FFI::find_library(); };
my $explicit = $ENV{RICEMATH_OPTIMSMALL_LIB} // $ENV{RICEMATH_OPTIM_SMALL_LIB} // q{};
SKIP: {
    skip 'native C library is not installed', 2 if !defined $native && $explicit eq q{};
    open my $pipe, q{-|}, $EXECUTABLE_NAME, '-I', $lib, '-e', $code
        or croak "Cannot run SYNOPSIS: $OS_ERROR";
    my $output = do { local $INPUT_RECORD_SEPARATOR = undef; <$pipe> }
        // q{};
    my $closed = close $pipe;
    ok $closed && $CHILD_ERROR == 0, 'SYNOPSIS exits with status 0';
    like $output, qr/\S/xms, 'SYNOPSIS prints results';
}

# Given Changes, when read, then it names the current version, with or without v.
my $changes = "$dist/Changes";
ok -f $changes, 'Changes exists';
( my $version = $Math::RiceMath::OptimSmall::VERSION ) =~ s/\Av//xms;
like -f $changes ? slurp($changes) : q{}, qr/(?<![\w.])v?\Q$version\E(?![\w.])/xms,
    'Changes names the current version';
done_testing;
