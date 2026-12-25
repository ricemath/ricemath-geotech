# Shared by the tests: the path of the repository root and the reading of a TSV file.
use strict;
use warnings;
use File::Spec;
use FindBin qw($Bin);

sub repo_root { return File::Spec->catdir( $Bin, File::Spec->updir, File::Spec->updir ) }

sub read_lines {
    my ($path) = @_;
    open my $fh, '<:raw', $path or die "cannot open $path: $!";
    my @lines = <$fh>;
    close $fh or die "cannot close $path: $!";
    chomp @lines;
    return @lines;
}

sub close_to {
    my ( $got, $want ) = @_;
    my $diff = abs( $got - $want );
    return $diff <= 1e-12 || $diff <= 1e-9 * ( abs($got) > abs($want) ? abs($got) : abs($want) );
}

1;
