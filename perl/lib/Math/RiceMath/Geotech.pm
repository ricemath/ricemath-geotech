package Math::RiceMath::Geotech;
use strict;
use warnings;
use Carp                            qw(croak);
use Scalar::Util                    qw(looks_like_number);
use Exporter                        qw(import);
use Math::RiceMath::Geotech::Native qw(fn addr new_detail read_detail check);
use Math::RiceMath::Geotech::Error;
use Math::RiceMath::Geotech::Uncertain;
use Math::RiceMath::Geotech::Settings;
use Math::RiceMath::Geotech::Functions;
use Math::RiceMath::Geotech::Arrays;

our $VERSION = 'v0.1.0';

Math::RiceMath::Geotech::Native::ffi();

my %WARNING = (1 => 'near_limit', 2 => 'outside_calibration');
my $default_settings;

Math::RiceMath::Geotech::Functions::install(\&_run, __PACKAGE__);
Math::RiceMath::Geotech::Arrays::install(__PACKAGE__, \&settings);

our @EXPORT_OK =
    (@Math::RiceMath::Geotech::Functions::NAMES, @Math::RiceMath::Geotech::Arrays::NAMES, qw(settings set_default describe));
our %EXPORT_TAGS = (all => \@EXPORT_OK);

# The settings object that a call uses when it has no `settings` option.
sub settings {
    $default_settings //= Math::RiceMath::Geotech::Settings->new;
    return $default_settings;
}

# Set one default setting for all later calls.
sub set_default {
    my ($key, $value) = @_;
    settings()->set($key, $value);
    return;
}

# Say which numbers are in use.
sub describe {
    my ($as_hash) = @_;
    return settings()->describe($as_hash);
}

sub function_names { return @Math::RiceMath::Geotech::Functions::NAMES }

sub _layout {
    my ($fields) = @_;
    my ($offset, @plan) = (0);
    for my $f (@{$fields}) {
        my ($name, $type) = @{$f};
        my $size = $type eq 'double' ? 8 : 4;
        $offset += (-$offset) % $size;
        push @plan, [$name, $type, $offset];
        $offset += $size;
    }
    $offset += (-$offset) % 8;
    return (\@plan, $offset);
}

sub _number {
    my ($name, $v) = @_;
    croak "argument $name: a number is needed" if !defined $v || ref $v || !looks_like_number($v);
    return $v + 0;
}

sub _std_devs {
    my ($names, $given) = @_;
    if (ref $given eq 'HASH') {
        my %known = map  { $_ => 1 } @{$names};
        my @bad   = grep { !$known{$_} } keys %{$given};
        croak "std_dev: no argument named $bad[0]" if @bad;
        return map { $given->{$_} // 0 } @{$names};
    }
    if (ref $given eq 'ARRAY') {
        croak 'std_dev: one number for each argument is needed' if @{$given} != @{$names};
        return @{$given};
    }
    croak 'std_dev: an array or a hash is needed';
}

sub _run {
    my ($name, @args) = @_;
    my $opt   = ref $args[-1] eq 'HASH' ? pop @args : {};
    my $form  = $Math::RiceMath::Geotech::Functions::FORMS{$name};
    my @names = @{$form->{args}};
    croak "$name: " . scalar(@names) . ' numbers are needed, not ' . scalar(@args) if @args != @names;
    my @values = map { _number($names[$_], $args[$_]) } 0 .. $#names;
    my $s      = $opt->{settings} // settings();
    return _run_uncertain($name, $form, \@values, $s, $opt)
        if defined $opt->{std_dev} || defined $opt->{correlation};
    my $detail = new_detail();
    my ($plan, $size) =
        $form->{out} eq 'double' ? (undef, 8) : _layout($Math::RiceMath::Geotech::Functions::SHAPES{$form->{out}});
    my $out    = "\0" x $size;
    my $symbol = $form->{with} ? "${name}_with" : $name;
    my @lead   = $form->{with} ? ('opaque')     : ();
    my $status = fn($symbol, @lead, (('double') x @values), 'opaque', 'opaque')
        ->(($form->{with} ? $s->ptr : ()), @values, addr(\$out), addr(\$detail));
    check($status, $detail);
    return unpack 'd', $out if !$plan;
    my %result;

    for my $f (@{$plan}) {
        my ($field, $type, $at) = @{$f};
        my $code = $type eq 'double' ? 'd' : $type eq 'int32_t' ? 'l' : 'L';
        $result{$field} = unpack "x$at $code", $out;
    }
    return \%result;
}

sub _run_uncertain {
    my ($name, $form, $values, $s, $opt) = @_;
    if (!$form->{propagate}) {
        Math::RiceMath::Geotech::Error->throw(
            kind     => 'Unavailable',
            argument => $name,
            reason   => 'no uncertain form'
        );
    }
    my $n         = @{$values};
    my @sd        = defined $opt->{std_dev} ? _std_devs($form->{args}, $opt->{std_dev}) : (0) x $n;
    my $val       = pack 'd*', @{$values};
    my $sds       = pack 'd*', @sd;
    my $corr_addr = 0;
    my $corr;
    if (defined $opt->{correlation}) {
        my @rows = @{$opt->{correlation}};
        croak "correlation must be a ${n}x$n matrix" if @rows != $n || grep { ref $_ ne 'ARRAY' || @{$_} != $n } @rows;
        $corr      = pack 'd*', map { @{$_} } @rows;
        $corr_addr = addr(\$corr);
    }
    my $out    = "\0" x 56;
    my $grad   = "\0" x (8 * $n);
    my $detail = new_detail();
    my $lead   = $form->{propagate_settings};
    my $status = fn("${name}_propagate", ($lead ? 'opaque' : ()), ('opaque') x 6)
        ->(($lead ? $s->ptr : ()), addr(\$val), addr(\$sds), $corr_addr, addr(\$out), addr(\$grad), addr(\$detail),);
    check($status, $detail);
    my ($value, $std_dev, $kind, $input) = unpack 'd d l Z32', $out;
    return Math::RiceMath::Geotech::Uncertain->new(
        value    => $value,
        std_dev  => $std_dev,
        warning  => $kind ? {kind => $WARNING{$kind}, input => $input} : undef,
        gradient => [unpack 'd*', $grad],
    );
}

1;
