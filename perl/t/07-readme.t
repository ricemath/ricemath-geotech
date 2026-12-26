use strict;
use warnings;
use Test::More;
use FindBin qw($Bin);
use lib "$Bin/../lib";
require "$Bin/lib_path.pl";
use File::Spec;

# The example of the user page runs, and its output equals the block that follows it.
my $text = join "\n", read_lines(File::Spec->catfile($Bin, File::Spec->updir, 'README.md'));
like($text, qr/\A<!-- user-page -->/, 'the page has its mark');
my ($code) = $text =~ /<!-- example -->\n```perl\n(.*?)```/s;
my ($want) = $text =~ /<!-- output -->\n```text\n(.*?)```/s;
ok(defined $code && defined $want, 'example and output found');
my $got = q{};
{
    open my $fh, '>', \$got or die "cannot capture: $!";
    local *STDOUT = $fh;
    ## no critic (BuiltinFunctions::ProhibitStringyEval)
    eval "package Example; $code; 1" or die $@;
    close $fh                        or die "cannot close: $!";
}
is($got, $want, 'the output of the example');
done_testing;
