use strict;
use warnings;
use Test::More;
use FindBin qw($Bin);
use lib "$Bin/../lib";
require "$Bin/lib_path.pl";
use File::Spec;
use version;
use JSON::PP qw(decode_json);

my $module    = join "\n", read_lines(File::Spec->catfile($Bin, '..', 'lib', 'Math', 'RiceMath', 'Geotech.pm'));
my ($version) = $module =~ /our \$VERSION = '([^']+)'/;
ok(defined $version, 'distribution version found');
my $cargo = File::Spec->catfile(repo_root(), 'Cargo.toml');
SKIP: {
    skip 'Cargo.toml is not shipped in the CPAN archive', 1 if !-f $cargo;
    my $manifest       = join "\n", read_lines($cargo);
    my ($rust_version) = $manifest =~ /^version = "([^"]+)"/m;
    is(version->parse($version)->normal, version->parse($rust_version)->normal, 'Perl and Cargo versions agree');
}
for my $name (qw(MANIFEST Changes LICENSE README.md)) {
    ok(-f File::Spec->catfile($Bin, '..', $name), "$name shipped");
}
my $license = join "\n", read_lines(File::Spec->catfile($Bin, '..', 'LICENSE'));
like($license, qr/MIT OR Apache-2\.0/, 'dual licence is explicit');
my $meta_file = File::Spec->catfile($Bin, '..', 'META.json');
SKIP: {
    skip 'META.json is generated when making the archive', 6 if !-f $meta_file;
    my $meta = decode_json(join "\n", read_lines($meta_file));
    is(version->parse($meta->{version})->normal, version->parse($version)->normal, 'archive metadata version agrees');
    my %licenses = map { $_ => 1 } @{$meta->{license}};
    is_deeply([sort keys %licenses], [qw(apache_2_0 mit)], 'archive metadata has both licences');
    is($meta->{author}[0],                  'Kevin J. Rice <info@ricemath.com>',            'archive author');
    is($meta->{resources}{homepage},        'https://ricemath.com',                         'archive homepage');
    is($meta->{resources}{repository}{web}, 'https://github.com/ricemath/ricemath-geotech', 'archive repository');
    ok(!exists $meta->{prereqs}{runtime}{requires}{'Alien::RiceMath'}, 'Alien is not a hard dependency');
}
done_testing;
