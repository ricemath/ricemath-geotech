package Math::RiceMath::Geotech::Native;
use strict;
use warnings;
use Carp           qw(croak);
use File::Basename qw(dirname);
use File::Spec;
use FFI::Platypus 2.00;
use FFI::CheckLib qw(find_lib);
use FFI::Platypus::Buffer qw(scalar_to_buffer);
use Exporter              qw(import);
use Math::RiceMath::Geotech::Error;

our @EXPORT_OK = qw(ffi fn fn_size addr new_detail read_detail check);

our $VERSION = '0.001';

use constant DETAIL_SIZE => 96;

my $ffi;
my %cache;

sub _candidates {
    my $name =
          $^O eq 'darwin'  ? 'libricemath_geotech_capi.dylib'
        : $^O eq 'MSWin32' ? 'ricemath_geotech_capi.dll'
        :                    'libricemath_geotech_capi.so';
    my $here = File::Spec->rel2abs(dirname(__FILE__));

    # lib/Math/RiceMath/Geotech -> the folder perl/ is four levels up.
    my $perl_dir = File::Spec->catdir($here, (File::Spec->updir) x 4);
    my $root     = File::Spec->catdir($perl_dir, File::Spec->updir);
    my $target   = $ENV{CARGO_TARGET_DIR} // File::Spec->catdir($root, 'target');
    return (
        File::Spec->catfile($target,   'release', $name),
        File::Spec->catfile($target,   'debug',   $name),
    );
}

# Alien::RiceMath is optional: an absent or unusable Alien falls through to the system.
sub _alien_library {
    my @paths;
    eval { require Alien::RiceMath; @paths = Alien::RiceMath->dynamic_libs; 1 } or return;
    my ($path) = grep { -f && /(?:lib)?ricemath_geotech_capi\.(?:so(?:\.[0-9.]+)?|dylib|dll)\z/ } @paths;
    return $path;
}

sub _library_path {
    return $ENV{RICEMATH_GEOTECH_LIB} if defined $ENV{RICEMATH_GEOTECH_LIB} && length $ENV{RICEMATH_GEOTECH_LIB};
    my $alien = _alien_library();
    return $alien if defined $alien;
    my $system = find_lib(lib => 'ricemath_geotech_capi');
    return $system if defined $system;
    my ($path) = grep { -f } _candidates();
    return $path if defined $path;
    croak 'Cannot find the ricemath-geotech C library; install ricemath-geotech-capi '
        . 'or Alien::RiceMath, and install FFI::Platypus and FFI::CheckLib; '
        . 'set RICEMATH_GEOTECH_LIB to the full shared-library path';
}

sub ffi {
    return $ffi if $ffi;
    my $path = _library_path();
    my $loaded = FFI::Platypus->new(api => 2);
    $loaded->lib($path);
    $ffi = $loaded;
    return $ffi;
}

# Call C function `$symbol` with the Platypus types `$types` (the result is sint32).
sub fn {
    my ($symbol, @types) = @_;
    my $key = join q{ }, $symbol, @types;
    return $cache{$key} //= ffi()->function("rm_geotech_$symbol" => \@types => 'sint32');
}

# Call a C function without arguments that returns a size_t.
sub fn_size {
    my ($symbol) = @_;
    return $cache{"size $symbol"} //= ffi()->function("rm_geotech_$symbol" => [] => 'size_t');
}

# The address of the bytes of a scalar. The scalar must stay alive and must not grow.
sub addr {
    my ($ref)     = @_;
    my ($pointer) = scalar_to_buffer($$ref);
    return $pointer;
}

sub new_detail { return "\0" x DETAIL_SIZE }

sub read_detail {
    my ($buf) = @_;
    my ($kind, $argument, $reason, $line) = unpack 'l Z32 Z48 L', $buf;
    return {kind => $kind, argument => $argument, reason => $reason, line => $line};
}

# Call and throw an error object when the status is not zero.
sub check {
    my ($status, $detail, $source) = @_;
    return 1 if $status == 0;
    die Math::RiceMath::Geotech::Error->from_status($status, read_detail($detail), $source);
}

1;
