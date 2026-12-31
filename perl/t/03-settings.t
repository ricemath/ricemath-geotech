use strict;
use warnings;
use Test::More;
use FindBin qw($Bin);
use lib "$Bin/../lib";
require "$Bin/lib_path.pl";
use File::Spec;
use File::Temp              qw(tempdir);
use Math::RiceMath::Geotech qw(:all);
use Math::RiceMath::Geotech::Settings;

plan skip_all => 'repository spec/ inputs are not shipped in the CPAN archive'
    if !-d File::Spec->catdir(repo_root(), 'spec');

# Replay spec/config_cases.tsv (read in place).
sub unescape {
    my ($t) = @_;
    my %map = (n => "\n", r => "\r", t => "\t");
    $t =~ s/\\([nrt])/$map{$1}/g;
    return $t;
}

my $cases = 0;
for my $line (read_lines(File::Spec->catfile(repo_root(), 'spec', 'config_cases.tsv'))) {
    next if $line =~ /\A#/ || $line eq q{};
    my ($id, $form, $text, $expect, $checks) = split /\t/, $line, 5;
    my $s      = Math::RiceMath::Geotech::Settings->new;
    my $method = $form eq 'yaml' ? 'apply_yaml' : 'apply_env_text';
    my $got    = eval { $s->$method(unescape($text)) };
    my $err    = $@;
    if ($expect =~ /\Aok (\d+)\z/) {
        is($got, $1, "$id: count") or diag "$err";
    } else {
        my ($kind, $eline) = $expect =~ /\Aerror (\w+) (\d+)\z/;
        isa_ok($err, 'Math::RiceMath::Geotech::Error', $id);
        is($err->kind, $kind,  "$id: kind") if ref $err;
        is($err->line, $eline, "$id: line") if ref $err;
    }
    for my $pair (split /;/, $checks // q{}) {
        my ($key, $want) = split /=/, $pair, 2;
        my ($v,   $sd)   = split / /, $want;
        my ($gv,  $gsd)  = $s->get($key);
        ok(close_to($gv, $v) && close_to($gsd, $sd), "$id: $key");
    }
    $cases++;
}
cmp_ok($cases, '>', 0, 'cases found');

# Default, file, environment, YAML text, describe.
my $s = Math::RiceMath::Geotech::Settings->new;
my ($c) = $s->get('constants.speed_of_light');
is($c, 299792458, 'default speed of light');

my $dir  = tempdir(CLEANUP => 1);
my $path = File::Spec->catfile($dir, 'geotech.yml');
open my $fh, '>:raw', $path or die "cannot write $path: $!";
print {$fh} "geotech:\n  constants.speed_of_light: 3e8\n  unit_weight_water: 9810\n" or die "cannot write: $!";
close $fh                                                                            or die "cannot close: $!";
my $f = Math::RiceMath::Geotech::Settings->from_file($path);
is(scalar $f->get('constants.speed_of_light'), 3e8, 'settings from a file');
like($f->describe, qr/from: file \Q$path\E/, 'describe names the file');
is($f->describe(1)->{unit_weight_water}{origin}, "file $path", 'origin of a described key is the file');

my $e = Math::RiceMath::Geotech::Settings->from_env({RICEMATH_GEOTECH_UNIT_WEIGHT_WATER => '9700', OTHER => 1});
is(scalar $e->get('unit_weight_water'), 9700, 'settings from variables');
like($e->describe, qr/from: environment variable RICEMATH_GEOTECH_UNIT_WEIGHT_WATER/, 'describe names the variable');

like($f->yaml, qr/\Ageotech:/, 'YAML text starts with the section');
my $copy = $f->copy;
is($copy->fingerprint, $f->fingerprint, 'copy has the same fingerprint');
$copy->set('constants.speed_of_light', 2.9e8);
$copy->set('unit_weight_water',        9800);
isnt($copy->fingerprint, $f->fingerprint, 'set changes the fingerprint');
is($copy->describe(1)->{unit_weight_water}{origin}, 'program', 'origin is program');

# A settings option changes a call; set_default changes the default.
my $before = unit_weight_dry(2650, 0.4);
my $with   = eval { unit_weight_dry(2650, 0.4, {settings => $copy}) };
ok(defined $with, 'settings option accepted') or diag "$@";
set_default('constants.speed_of_light', 2.9e8);
is(scalar settings()->get('constants.speed_of_light'), 2.9e8, 'set_default');
done_testing;
