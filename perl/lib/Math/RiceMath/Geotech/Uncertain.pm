package Math::RiceMath::Geotech::Uncertain;
use strict;
use warnings;
use overload '0+' => sub { $_[0]{value} }, '""' => \&to_string, fallback => 1;

our $VERSION = '0.001';

sub new {
    my ( $class, %f ) = @_;
    return bless {
        value    => $f{value},
        std_dev  => $f{std_dev} // 0,
        warning  => $f{warning},
        gradient => $f{gradient},
    }, $class;
}

sub value    { return $_[0]{value} }
sub std_dev  { return $_[0]{std_dev} }
sub warning  { return $_[0]{warning} }
sub gradient { return $_[0]{gradient} }

sub to_string {
    my $s = shift;
    my $text = "$s->{value} +/- $s->{std_dev}";
    if ( $s->{warning} ) {
        $text .= " (warning: $s->{warning}{kind}: $s->{warning}{input})";
    }
    return $text;
}

1;
