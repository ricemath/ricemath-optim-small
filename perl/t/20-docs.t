#!/usr/bin/env perl
use 5.020;
use strict;
use warnings;
use Test2::V0;
use English    qw( -no_match_vars );
use FindBin    qw($Bin);
use Cwd        qw(abs_path);
use Carp       qw(croak);
use File::Temp qw(tempdir);

# Outside a git clone the repository files are missing.
plan( skip_all => 'repository checkout required' )
    if !-e "$Bin/../../.git" || !-f "$Bin/../../Cargo.toml";

my $root   = abs_path("$Bin/../..");
my $marker = '<!-- expected output of perl/examples/example.pl -->';

sub slurp {
    my ($path) = @_;
    open my $handle, q{<}, $path or croak "Cannot open $path: $OS_ERROR";
    local $INPUT_RECORD_SEPARATOR = undef;
    my $text = <$handle>;
    close $handle or croak "Cannot close $path: $OS_ERROR";
    return $text;
}

my $doc    = slurp("$root/docs/perl.md");
my $script = slurp("$root/perl/examples/example.pl");

# Given the document, when its perl block is read, then it equals the example script.
my ($perl_block) = $doc =~ /^```perl\n(.*?)^```$/xmsg;
is $perl_block, $script, 'perl block equals perl/examples/example.pl';

# Given the example, when run, then its output equals the text block after the marker.
my ($expected) = $doc =~ /\Q$marker\E\n```text\n(.*?)^```$/xms;
ok defined $expected, 'document has the marker and a text block';
my $pid = open my $pipe, q{-|};
croak "Cannot fork: $OS_ERROR" if !defined $pid;
if ( !$pid ) {
    exec $EXECUTABLE_NAME, '-I', "$root/perl/lib", "$root/perl/examples/example.pl"
        or croak "Cannot run example: $OS_ERROR";
}
my $output = do { local $INPUT_RECORD_SEPARATOR = undef; <$pipe> }
    // q{};
close $pipe;    ## no critic (InputOutput::RequireCheckedClose) -- status is read from CHILD_ERROR
is $CHILD_ERROR, 0, 'example exits with status 0';
my @want = split /\n/xms, $expected // q{}, -1;
my @got  = split /\n/xms, $output, -1;
for my $index ( 0 .. ( @want > @got ? $#want : $#got ) ) {
    is $got[$index], $want[$index], 'output line ' . ( $index + 1 );
}

# Given each example of the page with a printed result, when it is written as it is and run alone
# with perl, then it prints that result. The library path comes from PERL5LIB only.
my $example_dir   = tempdir( CLEANUP => 1 );
my $example_count = 0;
## no critic (RegularExpressions::ProhibitComplexRegexes) -- one pattern reads each example block and its printed result
my $example_pattern = qr{
    ^ ( [ ]* ) ```(?:perl|code)\n
    ( (?: (?! \1 ```$ ) [^\n]* \n )* )
    \1 ```\n
    \s* \1 Printed[ ]result:\n
    \s* \1 ```(?:text|output)\n
    ( (?: (?! \1 ```$ ) [^\n]* \n )* )
    \1 ```$
}xm;
while ( $doc =~ /$example_pattern/xg ) {
    my ( $indent, $code, $want ) = ( $1, $2, $3 );
    $example_count++;
    ( my $source        = $code ) =~ s/^\Q$indent\E//xgm;
    ( my $expected_text = $want ) =~ s/^\Q$indent\E//xgm;
    my $file = "$example_dir/example_$example_count.pl";
    open my $example_handle, q{>}, $file or croak "Cannot write $file: $OS_ERROR";
    print {$example_handle} $source or croak "Cannot write $file: $OS_ERROR";
    close $example_handle           or croak "Cannot close $file: $OS_ERROR";
    local $ENV{PERL5LIB} = "$root/perl/lib" . ( defined $ENV{PERL5LIB} ? ":$ENV{PERL5LIB}" : q{} );
    open my $run, q{-|}, $EXECUTABLE_NAME, $file or croak "Cannot run $file: $OS_ERROR";
    my $printed = do { local $INPUT_RECORD_SEPARATOR = undef; <$run> }
        // q{};
    close $run;    ## no critic (InputOutput::RequireCheckedClose) -- status is read from CHILD_ERROR
    is $CHILD_ERROR, 0,              "example $example_count exits with status 0";
    is $printed,     $expected_text, "example $example_count prints its printed result";
}
ok $example_count > 0, 'the page has examples with a printed result';

# Given @EXPORT_OK, when compared with the document, then every name is in it.
require Math::RiceMath::OptimSmall;
for my $name (@Math::RiceMath::OptimSmall::EXPORT_OK) {
    like $doc, qr/`\Q$name\E`/xms, "document names $name";
}

done_testing;
