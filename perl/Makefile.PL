use strict;
use warnings;
use ExtUtils::MakeMaker;

WriteMakefile(
    NAME             => 'Math::RiceMath::Geotech',
    VERSION_FROM     => 'lib/Math/RiceMath/Geotech.pm',
    ABSTRACT         => 'Geotechnical engineering formulas over the ricemath-geotech C library',
    LICENSE          => 'open_source',
    MIN_PERL_VERSION => '5.020',
    PREREQ_PM        => {'FFI::Platypus' => '2.00', 'File::Temp' => 0, 'Test::More' => 0},
    TEST_REQUIRES    => {'Test::More'    => 0},
    test             => {TESTS           => 't/*.t'},
);
