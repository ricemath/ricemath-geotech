use strict;
use warnings;
use Test::More;
use FindBin qw($Bin);

# The gate runs perlcritic with perl/.perlcriticrc; this test checks that the file is there.
ok( -f "$Bin/../.perlcriticrc", 'perlcritic configuration exists' );
ok( -f "$Bin/../.perltidyrc",   'perltidy configuration exists' );
done_testing;
