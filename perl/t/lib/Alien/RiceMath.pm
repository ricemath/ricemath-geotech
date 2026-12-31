package Alien::RiceMath;
use strict;
use warnings;

# Test double: no installed Alien package or native library is needed for discovery checks.
our @paths;
sub dynamic_libs { return @paths }

1;
