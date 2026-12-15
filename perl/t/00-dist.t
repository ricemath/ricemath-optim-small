#!/usr/bin/env perl

use 5.020;
use strict;
use warnings;

use Test2::V0;
use English    qw( -no_match_vars );
use File::Find qw(find);
use FindBin    qw($Bin);
use Cwd        qw(abs_path);
use Carp       qw(croak);

my $dist = abs_path("$Bin/..");

# Given the dist, when loaded, then its public package is available.
ok lives { require Math::RiceMath::OptimSmall; }, "public module loads";

# Given MANIFEST, when compared with the dist, then neither side has missing files.
open my $manifest, q{<}, "$dist/MANIFEST"
  or croak "Cannot open MANIFEST: $OS_ERROR";
my @listed = <$manifest>;
close $manifest or croak "Cannot close MANIFEST: $OS_ERROR";
chomp @listed;

# MakeMaker appends descriptions after file names in a generated MANIFEST.
s/\s+.*\z//xms for @listed;
my $meta      = qr{(?: MY )? META [.] (?: yml | json )}xms;
my $build     = qr{Makefile (?: [.]old )? | pm_to_blib | blib/.*}xms;
my $generated = qr{\A (?: $meta | $build ) \z}xms;
@listed = sort grep { $_ !~ $generated } @listed;
my @actual;
find(
    {
        wanted => sub {
            if ( -f $File::Find::name ) {
                my $name = $File::Find::name;
                $name =~ s{\A\Q$dist\E/}{}xms;
                push @actual, $name if $name !~ $generated;
            }
            return;
        },
        no_chdir => 1,
    },
    $dist
);
is \@listed, [ sort @actual ],
  "MANIFEST lists every distribution file exactly once";
for my $name (@listed) {
    ok -f "$dist/$name", "MANIFEST entry exists: $name";
}

# Given Cargo.toml, when it exists, then the Perl version matches (a CPAN tarball has no Cargo.toml).
if ( -f "$dist/../Cargo.toml" ) {
    open my $cargo, q{<}, "$dist/../Cargo.toml"
      or croak "Cannot open Cargo.toml: $OS_ERROR";
    my $version;
    while ( my $line = <$cargo> ) {
        if ( $line =~ /\A version \s* = \s* " ([^"]+) " /xms ) {
            $version = $1;
            last;
        }
    }
    close $cargo or croak "Cannot close Cargo.toml: $OS_ERROR";
    ok defined $version, "Cargo package version found";
    ( my $perl_version = $Math::RiceMath::OptimSmall::VERSION ) =~ s/\A v//xms;
    is $perl_version, $version, "Perl and Cargo versions agree";
}

# Given the version, when checked, then it is a strict version string.
require version;
ok version::is_strict($Math::RiceMath::OptimSmall::VERSION),
  'VERSION is strict';

# Given the repository workflow, when inspected, then it has safe CPAN tag publishing rules.
my $workflow_path = "$dist/../.github/workflows/cpan.yml";
ok -f $workflow_path, 'CPAN workflow exists';
if ( -f $workflow_path ) {
    open my $workflow, q{<}, $workflow_path
      or croak "Cannot open $workflow_path: $OS_ERROR";
    my $workflow_text =
      do { local $INPUT_RECORD_SEPARATOR = undef; <$workflow> }
      // q{};
    close $workflow or croak "Cannot close $workflow_path: $OS_ERROR";
    like $workflow_text,
      qr/tags:\s*\[\s*['"]?v\*['"]?\s*,\s*['"]?perl-v\*['"]?\s*\]/xms,
      'workflow triggers on v* and perl-v* tags';
    like $workflow_text, qr/^\s{2}workflow_dispatch:\s*$/xms,
      'workflow supports manual test runs';
    like $workflow_text, qr/^\s{4}environment:\s*cpan\s*$/xms,
      'publish uses the cpan environment';
    like $workflow_text, qr/fastapi\.metacpan\.org\/v1\/release/xms,
      'publish checks MetaCPAN duplicates';
    my @workflow_lines = split /\n/xms, $workflow_text;
    my $publish_job    = join "\n",
      @workflow_lines[ grep { $_ >= 0 } 0 .. $#workflow_lines ];
    my $publish_start = 0;
    $publish_start++
      while $publish_start < @workflow_lines
      && $workflow_lines[$publish_start] ne '  publish:';
    $publish_job = join "\n",
      @workflow_lines[ $publish_start .. $#workflow_lines ];
    ok $publish_start < @workflow_lines, 'publish job exists';

    if ( defined $publish_job ) {
        my $push_gate = qr/if:\s*github[.]event_name\s*==\s*['"]push['"]/xms;
        my $ref_start = qr/startsWith\(\s*github[.]ref\s*,/xms;
        my $v_tag     = qr/refs\/tags\/v['"]\s*\)/xms;
        my $perl_tag  = qr/refs\/tags\/perl-v['"]\s*\)/xms;
        ok $publish_job   =~ $push_gate
          && $publish_job =~ $ref_start . $v_tag
          && $publish_job =~ $ref_start . $perl_tag,
          'publish is restricted to v* and perl-v* tag pushes';

        my ($upload_step) = $publish_job =~
          /\n      - name: Upload to CPAN\n(.*?)(?=\n      - |\z)/xms;
        ok defined $upload_step, 'CPAN upload step exists';
        if ( defined $upload_step ) {
            my $condition = qr/steps[.]release[.]outputs[.]exists/xms;
            my $false     = qr/==\s*['"]false['"]/xms;
            like $upload_step, qr/^\s+if:/xms . $condition . $false,
              'CPAN upload skips an existing release';
            like $upload_step, qr/cpan-upload\s+-u/xms,
              'publish uploads with cpan-upload';
        }
    }
}

done_testing;
