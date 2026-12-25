use strict;
use warnings;
use Test::More;
use FindBin qw($Bin);
use lib "$Bin/../lib";
use Math::RiceMath::Geotech qw(:all);

# One invalid input (not a number) for each function.
my $nan = 9**9**9 / 9**9**9;
my $count = 0;
for my $name ( Math::RiceMath::Geotech::function_names() ) {
    my $n  = scalar @{ $Math::RiceMath::Geotech::Functions::FORMS{$name}{args} };
    my $fn = Math::RiceMath::Geotech->can($name);
    my $ok = eval { $fn->( ($nan) x $n ); 1 };
    my $e  = $@;
    ok( !$ok, "$name: nan is an error" );
    isa_ok( $e, 'Math::RiceMath::Geotech::Error' );
    like( $e->kind, qr/\A(?:NotFinite|OutOfRange)\z/, "$name: kind" ) if ref $e;
    $count++;
}
cmp_ok( $count, '>', 0, 'functions checked' );

eval { void_ratio_from_porosity('abc') };
like( $@, qr/a number is needed/, 'text is not a number' );
eval { void_ratio_from_porosity( 0.4, 0.5 ) };
like( $@, qr/numbers are needed/, 'wrong count' );
eval { void_ratio_from_porosity( 0.4, { std_dev => [-1] } ) };
is( ref $@ ? $@->kind : q{}, 'BadStdDev', 'negative std_dev' );
done_testing;
