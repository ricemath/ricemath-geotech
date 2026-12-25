use strict;
use warnings;
use Test::More;
use FindBin qw($Bin);
use lib "$Bin/../lib";
use Math::RiceMath::Geotech qw(:all);

my $u = void_ratio_from_porosity( 0.375, { std_dev => [0.01] } );
isa_ok( $u, 'Math::RiceMath::Geotech::Uncertain' );
ok( abs( $u->value - 0.6 ) < 1e-12, 'value' );
ok( abs( $u->std_dev - 2.56 * 0.01 ) < 1e-9, 'std_dev is gradient times std_dev' );
is( scalar @{ $u->gradient }, 1, 'one gradient number' );
ok( !defined $u->warning, 'no warning' );

my $h = void_ratio_from_porosity( 0.375, { std_dev => { porosity => 0.01 } } );
is( $h->std_dev, $u->std_dev, 'std_dev by name' );

my $c = void_ratio_from_porosity( 0.375, { std_dev => [0.01], correlation => [ [1] ] } );
is( $c->std_dev, $u->std_dev, 'correlation matrix' );
eval { void_ratio_from_porosity( 0.375, { std_dev => [0.01], correlation => [ [1, 0], [0, 1] ] } ) };
like( $@, qr/matrix/, 'wrong matrix size' );
eval { void_ratio_from_porosity( 0.375, { std_dev => [ 0.01, 0.02 ] } ) };
like( $@, qr/one number for each argument/, 'wrong std_dev size' );
done_testing;
