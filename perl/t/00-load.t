use strict;
use warnings;
use Test::More;
use FindBin qw($Bin);
use lib "$Bin/../lib";

use_ok('Math::RiceMath::Geotech');
use_ok('Math::RiceMath::Geotech::Settings');
use_ok('Math::RiceMath::Geotech::Error');
cmp_ok( scalar( () = Math::RiceMath::Geotech::function_names() ), '>', 0, 'functions are installed' );
done_testing;
