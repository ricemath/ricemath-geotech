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

# Replay the lines of tests/data (read in place) for the functions with arrays, a choice or a text.
my $dir   = File::Spec->catdir(repo_root(), 'tests', 'data');
my %shape = (terzaghi_strip => ['continuous', 0], terzaghi_square_local => ['square', 1], terzaghi_circle => ['circular', 0]);
my %set   = ('-2.56' => 'nceer_msf_lower', '-3.3' => 'nceer_msf_upper');
my %count;
for my $file (qw(slices.tsv bearing.tsv liquefaction.tsv)) {
    for my $row (read_lines(File::Spec->catfile($dir, $file))) {
        my ($name, $in, $want, $extra) = split /\t/, $row, -1;
        next if !defined $want;
        my @v = split /;/, $in;
        if ($name =~ /\A(?:fellenius|bishop_simplified)_slices\z/) {
            my @cols = map {
                my $c = $_;
                [map { $v[$_ * 6 + $c] } 0 .. @v / 6 - 1]
            } 0 .. 5;
            my $got = $name eq 'fellenius_slices' ? fellenius_slices(@cols) : bishop_simplified_slices(@cols)->{factor};
            ok(close_to($got, $want), "$name($in) = $want") or diag "got $got";
        } elsif ($shape{$name}) {
            my $r = terzaghi_bearing_capacity(@v, {shape => $shape{$name}[0], local_shear => $shape{$name}[1]});
            ok(close_to($r->{q_ult}, $want), "$name q_ult = $want") or diag "got $r->{q_ult}";
            my @f = split /;/, $extra;
            ok(close_to($r->{nq}, $f[1]), "$name nq");
        } elsif ($name eq 'magnitude_scaling_factor' && $set{$v[1]}) {
            next if $v[0] > 7.5 && $v[1] == -3.3;
            my $got = magnitude_scaling_factor_set($v[0], $set{$v[1]});
            ok(close_to($got, $want), "magnitude_scaling_factor_set($v[0], $set{$v[1]}) = $want") or diag "got $got";
        } else {
            next;
        }
        $count{$name}++;
    }
}
for my $n (
    qw(fellenius_slices bishop_simplified_slices terzaghi_strip terzaghi_square_local terzaghi_circle magnitude_scaling_factor))
{
    cmp_ok($count{$n} // 0, '>', 0, "rows of $n replayed");
}

# The other functions: one value from a hand check of the definition.
my $p = layered_vertical_stress([2.0], [18000.0], 1.0, 1.0);
is_deeply([@{$p}{qw(total pore effective)}], [18000, 0, 18000], 'layered_vertical_stress');
my $k = equivalent_permeability([1, 1], [1e-5, 1e-7]);
ok(close_to($k->{along}, 5.05e-6) && close_to($k->{across}, 2 / (1e5 + 1e7)), 'equivalent_permeability');
my $f = rankine_lateral_force(0.33, 18000, 5, 0, 0, 1);
ok(close_to($f->{bottom_pressure}, 0.33 * 18000 * 5), 'rankine_lateral_force pressure');
my $w = retaining_wall_stability([200000, 0], [0, 50000], [1.5, 0], [0, 1.5], 3, 0.5, 0, 0);
ok(close_to($w->{overturning}, 4), 'retaining_wall_stability overturning');
is(pile_total_capacity([100, 200], 50), 350, 'pile_total_capacity');
my $c = circle_slices(5.0, 0.5, 2.0, 8.0, 8.0, -2.0, 6.0, 18000.0, 5000.0, 0.5, 0.0, 6);
is(scalar @{$c->{weight}}, 6, 'circle_slices gives one array for each column');
ok(fellenius_slices(@{$c}{qw(weight width alpha u c phi)}) > 0, 'slices from circle_slices feed fellenius_slices');
my $u = terzaghi_bearing_capacity(0, 18000, 18000, 2, 0.5235987755982988, {std_dev => {phi => 0.01}});
ok($u->std_dev > 0, 'terzaghi_bearing_capacity: uncertain form');
my $t = terzaghi_bearing_capacity(0, 18000, 18000, 2, 0.5235987755982988, {calibration => 'ufc_table_5_2'});
ok($t->{q_ult} > 0, 'terzaghi_bearing_capacity: calibration set');
my $b = bishop_simplified_slices([1e4], [1], [0.3], [0], [5e3], [0.5], {max_iterations => 20});
ok($b->{converged}, 'bishop_simplified_slices: converged');

# One invalid input for each kind: arrays of different length, an empty array, a value out of range.
sub kind_of {
    my ($code) = @_;
    eval { $code->(); 1 } and return 'none';
    return ref $@ ? $@->kind : 'text';
}
is(kind_of(sub { equivalent_permeability([1, 1], [1e-5]) }),                       'Length',     'different length');
is(kind_of(sub { layered_vertical_stress([1, 1], [18000], 1, 1) }),                'Length',     'different length (layers)');
is(kind_of(sub { fellenius_slices([1], [1], [0.3], [0], [5e3], []) }),             'Length',     'different length (slices)');
is(kind_of(sub { retaining_wall_stability([1], [1, 2], [1], [1], 2, 0.5, 0, 0) }), 'Length',     'different length (forces)');
is(kind_of(sub { pile_total_capacity([], 1) }),                                    'OutOfRange', 'empty array');
is(kind_of(sub { fellenius_slices([], [], [], [], [], []) }),                      'OutOfRange', 'empty slices');
is(kind_of(sub { fellenius_slices([1], [1], [0.3], [0], [5e3], [9]) }),            'OutOfRange', 'phi out of range');
is(kind_of(sub { rankine_lateral_force(0.33, 18000, -5, 0, 0, 1) }),               'OutOfRange', 'h out of range');
is(kind_of(sub { terzaghi_bearing_capacity(0, 18000, 18000, 2, 9) }),              'OutOfRange', 'phi out of range (Terzaghi)');
is(kind_of(sub { terzaghi_bearing_capacity(0, 18000, 18000, 2, 0.5, {shape => 'oval'}) }), 'BadIndex',   'unknown shape');
is(kind_of(sub { magnitude_scaling_factor_set(7.5, 'nope') }),                             'UnknownSet', 'unknown set key');
is(kind_of(sub { circle_slices(5, 0.5, 2, 8, 8, -2, 6, 18000, 5000, 0.5, 0, 0) }),         'OutOfRange', 'zero slices');
done_testing;
