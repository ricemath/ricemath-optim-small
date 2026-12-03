use 5.020;
use strict;
use warnings;

use Test2::V0;
use English qw( -no_match_vars );
use File::Find qw(find);
use FindBin qw($Bin);
use Cwd qw(abs_path);

my $dist = abs_path("$Bin/..");

# Given the dist, when loaded, then its public package is available.
ok lives { require Math::RiceMath::OptimSmall; }, "public module loads";

# Given MANIFEST, when compared with the dist, then neither side has missing files.
open my $manifest, q{<}, "$dist/MANIFEST" or die "Cannot open MANIFEST: $OS_ERROR";
my @listed = sort map { chomp; $_ } <$manifest>;
close $manifest or die "Cannot close MANIFEST: $OS_ERROR";
my @actual;
find(
    {
        wanted => sub {
            if ( -f $File::Find::name ) {
                my $name = $File::Find::name;
                $name =~ s{\A\Q$dist\E/}{}xms;
                push @actual, $name;
            }
            return;
        },
        no_chdir => 1,
    },
    $dist
);
is \@listed, [ sort @actual ], "MANIFEST lists every distribution file exactly once";
for my $name (@listed) {
    ok -f "$dist/$name", "MANIFEST entry exists: $name";
}

# Given Cargo.toml, when versions are compared, then the Perl version matches.
open my $cargo, q{<}, "$dist/../Cargo.toml" or die "Cannot open Cargo.toml: $OS_ERROR";
my $version;
while ( my $line = <$cargo> ) {
    if ( $line =~ /\A version \s* = \s* " ([^"]+) " /xms ) {
        $version = $1;
        last;
    }
}
close $cargo or die "Cannot close Cargo.toml: $OS_ERROR";
ok defined $version, "Cargo package version found";
is $Math::RiceMath::OptimSmall::VERSION, $version, "Perl and Cargo versions agree";

done_testing;
