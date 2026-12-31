use strict;
use warnings;
use Test::More;
use FindBin qw($Bin);
use lib "$Bin/../lib";
require "$Bin/lib_path.pl";
use File::Spec;
use Math::RiceMath::Geotech;

plan skip_all => 'repository capi/ inputs are not shipped in the CPAN archive'
    if !-d File::Spec->catdir(repo_root(), 'capi');

# The C header is the list of the functions. Read the names; fail when none is found.
my $header = File::Spec->catfile(repo_root(), 'capi', 'include', 'ricemath_geotech.h');
my (%all, %extra_input);
for my $line (read_lines($header)) {
    $all{$1} = 1 if $line =~ /\Aint32_t rm_geotech_(\w+)\(/;

    # A propagate form with an extra first input (a setting) has no form in the finished languages.
    $extra_input{$1} = 1 if $line =~ /\A\/\* `_propagate` form of `(\w+)`: \d+ inputs, the first is/;
}
my @names = sort keys %all;
cmp_ok(scalar @names, '>', 0, 'function names found in the header');

my %form = %Math::RiceMath::Geotech::Functions::FORMS;
my @base = grep { !/\Asettings_|_(?:batch|u|propagate|with|table)\z/ } @names;
my ($wrapped, @open) = (0);
for my $b (@base) {
    if (exists $form{$b}) {
        $wrapped++;
        ok(Math::RiceMath::Geotech->can($b), "$b is a function of the package");
        if ($all{"${b}_u"} && $all{"${b}_propagate"} && !$extra_input{$b}) {
            ok($form{$b}{propagate}, "$b has its uncertain form");
        }
        ok(!$form{$b}{with} || $all{"${b}_with"}, "$b: settings form is in the header");
    } elsif (my $a = $Math::RiceMath::Geotech::Arrays::FORMS{$b}) {
        $wrapped++;
        ok(Math::RiceMath::Geotech->can($b), "$b is a function of the package");
        ok(!$a->{with}             || $all{"${b}_with"},      "$b: settings form is in the header");
        ok(!$a->{propagate}        || $all{"${b}_propagate"}, "$b: uncertain form is in the header");
        ok(!$a->{table}            || $all{"${b}_table"},     "$b: calibration form is in the header");
        ok(!$all{"${b}_with"}      || $a->{with},             "$b: the settings form is used");
        ok(!$all{"${b}_propagate"} || $a->{propagate},        "$b: the uncertain form is used");
        ok(!$all{"${b}_table"}     || $a->{table},            "$b: the calibration form is used");
    } else {
        push @open, $b;
    }
}
cmp_ok($wrapped, '>', 0, 'some functions are wrapped');
for my $w (keys %form, keys %Math::RiceMath::Geotech::Arrays::FORMS) {
    ok($all{$w}, "$w is in the header");
}

# A function of the header that the package lacks fails the test and names the function.
is_deeply(\@open, [], 'every function of the header is in the package') or diag('missing: ' . join ' ', @open);
done_testing;
