use strict;
use warnings;
use Test::More;
use FindBin qw($Bin);
use lib "$Bin/../lib";
require "$Bin/lib_path.pl";
use File::Spec;
use Math::RiceMath::Geotech qw(:all);

plan skip_all => 'repository tests/ inputs are not shipped in the CPAN archive'
    if !-d File::Spec->catdir(repo_root(), 'tests');

# Replay the reference files of tests/data (read in place) through the package.
my $dir = File::Spec->catdir(repo_root(), 'tests', 'data');
opendir my $dh, $dir or die "cannot open $dir: $!";
my @files = sort grep { /\.tsv\z/ } readdir $dh;
closedir $dh;
cmp_ok(scalar @files, '>', 0, 'reference files found');

my %form = %Math::RiceMath::Geotech::Functions::FORMS;
my ($replayed, $exact) = (0, 0);
for my $file (@files) {
    for my $row (read_lines(File::Spec->catfile($dir, $file))) {
        my @c = split /\t/, $row, -1;
        next if @c < 3 || !exists $form{$c[0]} || $form{$c[0]}{out} ne 'double';
        my @v   = split /;/, $c[1];
        my $ref = $c[2];
        next if grep { !/\A[-+]?[\d.]+(?:[eE][-+]?\d+)?\z/ } @v, $ref;
        next if @v != @{$form{$c[0]}{args}};
        my $fn  = Math::RiceMath::Geotech->can($c[0]);
        my $got = $fn->(@v);
        ok(close_to($got, $ref), "$c[0]($c[1]) = $ref") or diag "got $got";
        $replayed++;

        if ($form{$c[0]}{propagate}) {
            my $u = $fn->(@v, {std_dev => [(0) x @v]});
            is($u->value,   $got, "$c[0]: exact inputs give the plain value");
            is($u->std_dev, 0,    "$c[0]: exact inputs give std_dev 0");
            $exact++;
        }
    }
}
cmp_ok($replayed, '>=', 40, 'enough rows replayed');
cmp_ok($exact,    '>=', 30, 'enough exact checks');
done_testing;
