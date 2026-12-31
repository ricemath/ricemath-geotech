use strict;
use warnings;
use Test::More;
use FindBin qw($Bin);
use lib "$Bin/../lib";
use File::Spec;
use Math::RiceMath::Geotech::Native;

# Isolate discovery from the host's installed libraries and optional Alien module.
{
    package Alien::RiceMath;
    our @paths;
    sub dynamic_libs { return @paths }
}
$INC{'Alien/RiceMath.pm'} = __FILE__;
my $native = 'Math::RiceMath::Geotech::Native';
my ($system, @repository, @calls);
{
    no warnings 'redefine';
    local *Math::RiceMath::Geotech::Native::find_lib = sub {
        push @calls, 'system';
        return $system;
    };
    local *Math::RiceMath::Geotech::Native::_candidates = sub {
        push @calls, 'repository';
        return @repository;
    };
    local $ENV{RICEMATH_GEOTECH_LIB} = __FILE__;
    is($native->_library_path, __FILE__, 'explicit path has first priority');
    is_deeply(\@calls, [], 'explicit path avoids lower priority discovery');
    delete $ENV{RICEMATH_GEOTECH_LIB};
    $system = __FILE__;
    is($native->_library_path, __FILE__, 'absent Alien library falls back to system');
    is_deeply(\@calls, ['system'], 'system precedes repository');
    $system = undef;
    @repository = (__FILE__);
    is($native->_library_path, __FILE__, 'repository is the final fallback');
    @repository = ();
    my $ok = eval { $native->ffi; 1 };
    ok(!$ok, 'missing library fails');
    my $error = $@;
    like($error, qr/RICEMATH_GEOTECH_LIB/, 'one error names the library variable');
    like($error, qr/ricemath-geotech-capi/, 'error names the C library package');
    like($error, qr/Alien::RiceMath/, 'error names the optional Alien package');
    like($error, qr/FFI::Platypus.*FFI::CheckLib/, 'error names the Perl dependencies');
    is(scalar(() = $error =~ /Cannot find/g), 1, 'only one discovery error');
}

# The real repository candidates use the platform's shared library suffix.
my @candidates = $native->_candidates;
my $suffix = $^O eq 'darwin' ? 'dylib' : $^O eq 'MSWin32' ? 'dll' : 'so';
like($candidates[0], qr/ricemath_geotech_capi\.\Q$suffix\E\z/, 'platform library name');
done_testing;
