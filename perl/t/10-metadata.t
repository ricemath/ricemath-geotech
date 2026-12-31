use strict;
use warnings;
use Test::More;
use FindBin qw($Bin);
use lib "$Bin/../lib";
require "$Bin/lib_path.pl";
use File::Spec;
use version;

my $module = join "\n", read_lines(File::Spec->catfile($Bin, '..', 'lib', 'Math', 'RiceMath', 'Geotech.pm'));
my ($version) = $module =~ /our \$VERSION = '([^']+)'/;
ok(defined $version, 'distribution version found');
my $cargo = File::Spec->catfile(repo_root(), 'Cargo.toml');
SKIP: {
    skip 'Cargo.toml is not shipped in the CPAN archive', 1 if !-f $cargo;
    my $manifest = join "\n", read_lines($cargo);
    my ($rust_version) = $manifest =~ /^version = "([^"]+)"/m;
    is(version->parse($version)->normal, version->parse($rust_version)->normal, 'Perl and Cargo versions agree');
}
for my $name (qw(MANIFEST Changes LICENSE README.md)) {
    ok(-f File::Spec->catfile($Bin, '..', $name), "$name shipped");
}
my $license = join "\n", read_lines(File::Spec->catfile($Bin, '..', 'LICENSE'));
like($license, qr/MIT OR Apache-2\.0/, 'dual licence is explicit');
done_testing;
