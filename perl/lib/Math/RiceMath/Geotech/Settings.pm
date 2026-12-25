package Math::RiceMath::Geotech::Settings;
use strict;
use warnings;
use Carp qw(croak);
use Math::RiceMath::Geotech::Native qw();
use Math::RiceMath::Geotech::Error;

our $VERSION = '0.001';

my $ENV_PREFIX = 'RICEMATH_GEOTECH_';
my $N          = 'Math::RiceMath::Geotech::Native';

sub new {
    my ($class) = @_;
    my $size  = $N->can('fn')->('settings_size')->();
    my $align = $N->can('fn')->('settings_align')->();
    my $self  = bless { raw => "\0" x ( $size + $align ), origin => {} }, $class;
    my $base  = $N->can('addr')->( \$self->{raw} );
    $self->{ptr} = $base + ( -$base ) % $align;
    my $detail = $N->can('new_detail')->();
    my $status = $N->can('fn')->( 'settings_default', 'opaque', 'opaque' )
        ->( $self->{ptr}, $N->can('addr')->( \$detail ) );
    $N->can('check')->( $status, $detail );
    return $self;
}

sub ptr { return $_[0]{ptr} }

sub _call {
    my ( $self, $symbol, $types, $source, $build ) = @_;
    my $detail = $N->can('new_detail')->();
    my @keep;
    my @args = $build->( \@keep );
    my $status = $N->can('fn')->( $symbol, @{$types}, 'opaque' )
        ->( $self->{ptr}, @args, $N->can('addr')->( \$detail ) );
    $N->can('check')->( $status, $detail, $source );
    return \@keep;
}

sub get {
    my ( $self, $key ) = @_;
    my $out = "\0" x 16;
    $self->_call(
        'settings_get', [ 'opaque', 'opaque', 'size_t', 'opaque' ], q{},
        sub { ( $self->{ptr}, $N->can('addr')->( \$key ), length $key, $N->can('addr')->( \$out ) ) },
    ) if 0;
    my $detail = $N->can('new_detail')->();
    my $status = $N->can('fn')->( 'settings_get', qw(opaque opaque size_t opaque opaque) )
        ->( $self->{ptr}, $N->can('addr')->( \$key ), length $key, $N->can('addr')->( \$out ),
        $N->can('addr')->( \$detail ) );
    $N->can('check')->( $status, $detail );
    my ( $value, $sd ) = unpack 'd d', $out;
    return wantarray ? ( $value, $sd ) : $value;
}

sub _set_one {
    my ( $self, $key, $value ) = @_;
    my $detail = $N->can('new_detail')->();
    my $status;
    my $kaddr = $N->can('addr')->( \$key );
    my $daddr = $N->can('addr')->( \$detail );
    if ( ref $value eq 'HASH' ) {
        $status = $N->can('fn')->( 'settings_set_fraction', qw(opaque opaque size_t sint64 sint64 opaque) )
            ->( $self->{ptr}, $kaddr, length $key, $value->{numerator}, $value->{denominator}, $daddr );
    }
    elsif ( defined $value && $value !~ /\A[-+]?(?:\d+\.?\d*|\.\d+)(?:[eE][-+]?\d+)?\z/ ) {
        my $text = "$value";
        $status = $N->can('fn')->( 'settings_set_named', qw(opaque opaque size_t opaque size_t opaque) )
            ->( $self->{ptr}, $kaddr, length $key, $N->can('addr')->( \$text ), length $text, $daddr );
    }
    else {
        my ( $v, $sd ) = ref $value eq 'ARRAY' ? @{$value} : ( $value, 0 );
        $status = $N->can('fn')->( 'settings_set', qw(opaque opaque size_t double double opaque) )
            ->( $self->{ptr}, $kaddr, length $key, $v, $sd // 0, $daddr );
    }
    return $N->can('check')->( $status, $detail, q{} );
}

sub _snapshot {
    my ($self) = @_;
    my %now;
    for my $key ( $self->keys ) {
        my @v = eval { $self->get($key) };
        $now{$key} = join q{ }, @v if @v;
    }
    return \%now;
}

sub _note {
    my ( $self, $before, $origin ) = @_;
    my $after = $self->_snapshot;
    for my $key ( keys %{$after} ) {
        $self->{origin}{$key} = $origin if ( $before->{$key} // q{} ) ne $after->{$key};
    }
    return;
}

sub set {
    my ( $self, $key, $value ) = @_;
    my $before = $self->_snapshot;
    $self->_set_one( $key, $value );
    $self->_note( $before, 'program' );
    return $self;
}

sub _apply {
    my ( $self, $symbol, $text, $source ) = @_;
    my $detail = $N->can('new_detail')->();
    my $count  = "\0" x 8;
    my $before = $self->_snapshot;
    my $status = $N->can('fn')->( $symbol, qw(opaque opaque size_t opaque opaque) )
        ->( $self->{ptr}, $N->can('addr')->( \$text ), length $text, $N->can('addr')->( \$count ),
        $N->can('addr')->( \$detail ) );
    $N->can('check')->( $status, $detail, $source );
    $self->_note( $before, $source ne q{} ? "file $source" : 'program' );
    return unpack 'Q', $count;
}

sub apply_yaml {
    my ( $self, $text, $source ) = @_;
    return $self->_apply( 'settings_apply_yaml', $text, $source // q{} );
}

sub apply_env_text {
    my ( $self, $text, $source ) = @_;
    return $self->_apply( 'settings_apply_env_text', $text, $source // q{} );
}

sub apply_environ {
    my ( $self, $environ ) = @_;
    $environ //= \%ENV;
    my $total = 0;
    for my $name ( sort grep { index( $_, $ENV_PREFIX ) == 0 } keys %{$environ} ) {
        my $value  = $environ->{$name};
        my $detail = $N->can('new_detail')->();
        my $used   = "\0" x 4;
        my $before = $self->_snapshot;
        my $status = $N->can('fn')->( 'settings_apply_env_var', qw(opaque opaque size_t opaque size_t opaque opaque) )
            ->( $self->{ptr}, $N->can('addr')->( \$name ), length $name, $N->can('addr')->( \$value ),
            length $value, $N->can('addr')->( \$used ), $N->can('addr')->( \$detail ) );
        $N->can('check')->( $status, $detail, "environment variable $name" );
        $self->_note( $before, "environment variable $name" );
        $total += unpack 'l', $used;
    }
    return $total;
}

sub apply_file {
    my ( $self, $path ) = @_;
    open my $fh, '<:raw', $path or croak "cannot open $path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "cannot close $path: $!";
    return $self->apply_yaml( $text, $path );
}

sub from_file {
    my ( $class, $path ) = @_;
    my $s = $class->new;
    $s->apply_file($path);
    return $s;
}

sub from_env {
    my ( $class, $environ ) = @_;
    my $s = $class->new;
    $s->apply_environ($environ);
    return $s;
}

sub yaml {
    my ($self) = @_;
    my $detail = $N->can('new_detail')->();
    my $need   = "\0" x 8;
    my $none   = 0;
    $N->can('fn')->( 'settings_yaml', qw(opaque opaque size_t opaque opaque) )
        ->( $self->{ptr}, $none, 0, $N->can('addr')->( \$need ), $N->can('addr')->( \$detail ) );
    my $size = unpack 'Q', $need;
    my $buf  = "\0" x $size;
    my $status = $N->can('fn')->( 'settings_yaml', qw(opaque opaque size_t opaque opaque) )
        ->( $self->{ptr}, $N->can('addr')->( \$buf ), $size, $N->can('addr')->( \$need ),
        $N->can('addr')->( \$detail ) );
    $N->can('check')->( $status, $detail );
    $buf =~ s/\0.*\z//s;
    return $buf;
}

sub fingerprint {
    my ($self) = @_;
    my $out    = "\0" x 8;
    my $detail = $N->can('new_detail')->();
    my $status = $N->can('fn')->( 'settings_fingerprint', qw(opaque opaque opaque) )
        ->( $self->{ptr}, $N->can('addr')->( \$out ), $N->can('addr')->( \$detail ) );
    $N->can('check')->( $status, $detail );
    return unpack 'Q', $out;
}

sub copy {
    my ($self) = @_;
    my $s = ref($self)->new;
    $s->apply_yaml( $self->yaml );
    %{ $s->{origin} } = %{ $self->{origin} };
    return $s;
}

sub _info {
    my ( $index, $field ) = @_;
    my $buf    = "\0" x 512;
    my $need   = "\0" x 8;
    my $detail = $N->can('new_detail')->();
    my $status = $N->can('fn')->( 'settings_info', qw(size_t sint32 opaque size_t opaque opaque opaque) )
        ->( $index, $field, $N->can('addr')->( \$buf ), 512, $N->can('addr')->( \$need ), 0,
        $N->can('addr')->( \$detail ) );
    return if $status != 0;
    $buf =~ s/\0.*\z//s;
    return $buf;
}

sub keys {
    my @keys;
    my $count = $N->can('fn')->('settings_info_count')->();
    for my $i ( 0 .. $count - 1 ) {
        my $key = _info( $i, 0 );
        push @keys, $key if defined $key;
    }
    return @keys;
}

# Which numbers are in use: one block of three lines for each key.
sub describe {
    my ( $self, $as_hash ) = @_;
    my $count = $N->can('fn')->('settings_info_count')->();
    my ( %rows, @order );
    for my $i ( 0 .. $count - 1 ) {
        my $key = _info( $i, 0 );
        next if !defined $key;
        my ( $value, $sd ) = eval { $self->get($key) };
        next if !defined $value;
        push @order, $key;
        $rows{$key} = {
            value    => $value,
            std_dev  => $sd,
            unit     => _info( $i, 1 ) // q{-},
            citation => _info( $i, 2 ) // q{},
            origin   => $self->{origin}{$key} // 'default',
        };
    }
    return \%rows if $as_hash;
    my $text = q{};
    for my $key (@order) {
        my $r = $rows{$key};
        $text .= "$key = $r->{value}" . ( $r->{std_dev} ? " +- $r->{std_dev}" : q{} ) . " [$r->{unit}]\n";
        $text .= "    source: $r->{citation}\n    from: $r->{origin}\n";
    }
    return $text;
}

1;
