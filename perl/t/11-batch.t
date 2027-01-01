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

# Replay the rows of tests/data/soil.tsv through the array forms: one call for all rows of a function.
my $file = File::Spec->catfile(repo_root(), 'tests', 'data', 'soil.tsv');
my %rows;
for my $row (read_lines($file)) {
    my ($name, $in, $want) = split /\t/, $row, -1;
    next if !defined $want || $in !~ /\A[-+\d.eE;]+\z/;
    push @{$rows{$name}}, [[split /;/, $in], $want];
}

my %batch = (
    critical_hydraulic_gradient => \&critical_hydraulic_gradient_batch,
    darcy_velocity              => \&darcy_velocity_batch,
    effective_vertical_stress   => \&effective_vertical_stress_batch,
    mohr_coulomb_shear_strength => \&mohr_coulomb_shear_strength_batch,
    unit_weight_dry             => \&unit_weight_dry_batch,
    unit_weight_saturated       => \&unit_weight_saturated_batch,
    void_ratio_from_porosity    => \&void_ratio_from_porosity_batch,
);
for my $name (sort keys %batch) {
    my @r = @{$rows{$name} // []};
    cmp_ok(scalar @r, '>', 0, "$name: rows found");
    my $width = @{$r[0][0]};
    my @cols  = map {
        my $c = $_;
        [map { $_->[0][$c] } @r]
    } 0 .. $width - 1;
    my $got = $batch{$name}->(@cols);
    is(scalar @{$got}, scalar @r, "$name: one result for each row");
    for my $i (0 .. $#r) {
        ok(close_to($got->[$i], $r[$i][1]), "$name batch row $i = $r[$i][1]") or diag "got $got->[$i]";
    }
}

# The settings forms and the settings check.
for my $name (qw(unit_weight_dry unit_weight_moist unit_weight_saturated unit_weight_buoyant)) {
    for my $r (@{$rows{$name}}) {
        ok(
            close_to(
                Math::RiceMath::Geotech->can($name)->(@{$r->[0]}, {settings => Math::RiceMath::Geotech::settings()}),
                $r->[1]
            ),
            "$name with the settings = $r->[1]"
        );
    }
}
ok(Math::RiceMath::Geotech::settings()->validate, 'the default settings are valid');
my $err = eval { darcy_velocity_batch([1], [1, 2]); 1 } ? undef : $@;
isa_ok($err, 'Math::RiceMath::Geotech::Error', 'arrays of different length');
done_testing;
