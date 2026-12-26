package Math::RiceMath::Geotech::Error;
use strict;
use warnings;
use overload '""' => \&message, 'bool' => sub { 1 }, fallback => 1;

our $VERSION = '0.001';

my %KINDS = (
    1  => 'NullPointer',
    3  => 'OutOfRange',
    4  => 'NotFinite',
    5  => 'BadStdDev',
    6  => 'BadCorrelation',
    7  => 'Unavailable',
    8  => 'BadUtf8',
    10 => 'BufferTooSmall',
    11 => 'BadIndex',
    12 => 'Length',
    32 => 'UnknownKey',
    33 => 'UnknownSet',
    34 => 'BadNumber',
    35 => 'OutOfRange',
    36 => 'NegativeStdDev',
    37 => 'BadSyntax',
    38 => 'TooDeep',
    39 => 'DuplicateKey',
    40 => 'DuplicateSection',
    41 => 'NotSupported',
);

sub new {
    my ($class, %f) = @_;
    return bless {
        kind     => $f{kind}     // 'Internal',
        argument => $f{argument} // q{},
        reason   => $f{reason}   // q{},
        line     => $f{line}     // 0,
        source   => $f{source}   // q{},
    }, $class;
}

sub from_status {
    my ($class, $status, $detail, $source) = @_;
    return $class->new(
        kind     => $KINDS{$status} // "Status$status",
        argument => $detail->{argument},
        reason   => $detail->{reason},
        line     => $detail->{line},
        source   => $source // q{},
    );
}

sub throw {
    my ($class, %f) = @_;
    die $class->new(%f);
}

sub kind     { return $_[0]{kind} }
sub argument { return $_[0]{argument} }
sub reason   { return $_[0]{reason} }
sub line     { return $_[0]{line} }
sub source   { return $_[0]{source} }

sub message {
    my $s     = shift;
    my $where = $s->{source} ne q{}   ? "$s->{source}: "    : q{};
    my $at    = $s->{line}            ? "line $s->{line}: " : q{};
    my $arg   = $s->{argument} ne q{} ? " ($s->{argument})" : q{};
    my $why   = $s->{reason} ne q{}   ? ": $s->{reason}"    : q{};
    return "$where$at$s->{kind}$arg$why";
}

1;
