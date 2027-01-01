package Math::RiceMath::Geotech::Arrays;
use strict;
use warnings;
use Carp                            qw(croak);
use Scalar::Util                    qw(looks_like_number);
use Math::RiceMath::Geotech::Native qw(fn addr new_detail check);
use Math::RiceMath::Geotech::Error;
use Math::RiceMath::Geotech::Uncertain;

our $VERSION = '0.001';

# Functions with a list of layers or slices (one array for each column), a text or a choice.
# They only pack the inputs, call the C library and unpack the result: no formula is here.
# `with`: a settings form exists. `propagate`: an uncertain form exists. `table`: a calibration form exists.
our %FORMS = (
    layered_vertical_stress      => {with => 1, propagate => 0, table => 0},
    equivalent_permeability      => {with => 0, propagate => 0, table => 0},
    rankine_lateral_force        => {with => 0, propagate => 0, table => 0},
    retaining_wall_stability     => {with => 0, propagate => 0, table => 0},
    terzaghi_bearing_capacity    => {with => 1, propagate => 1, table => 1},
    fellenius_slices             => {with => 0, propagate => 0, table => 0},
    bishop_simplified_slices     => {with => 0, propagate => 0, table => 0},
    circle_slices                => {with => 0, propagate => 0, table => 0},
    pile_total_capacity          => {with => 0, propagate => 0, table => 0},
    magnitude_scaling_factor_set => {with => 0, propagate => 0, table => 0},
);

# Functions that take one array for each input and give one array: `settings` says that the C function takes settings.
our %BATCH = (
    critical_hydraulic_gradient_batch  => {settings => 0, args => [qw(specific_gravity void_ratio)]},
    darcy_velocity_batch               => {settings => 0, args => [qw(permeability gradient)]},
    effective_vertical_stress_batch    => {settings => 0, args => [qw(total_stress pore_pressure)]},
    mohr_coulomb_shear_strength_batch  => {settings => 0, args => [qw(cohesion effective_stress friction_angle)]},
    unit_weight_dry_batch              => {settings => 1, args => [qw(specific_gravity void_ratio)]},
    unit_weight_saturated_batch        => {settings => 1, args => [qw(specific_gravity void_ratio)]},
    void_ratio_from_porosity_batch     => {settings => 0, args => [qw(porosity)]},
);
our @NAMES = sort(keys %FORMS, keys %BATCH);

my %SHAPE   = (continuous => 0, square => 1, circular => 2);
my %WARNING = (1 => 'near_limit', 2 => 'outside_calibration');
my @SLICE   = qw(weight width alpha u c phi);
my @BEARING = qw(q_ult term_c term_q term_g nc nq ng pc pq pg);
my @WALL    = qw(vertical horizontal resisting_moment overturning_moment overturning sliding eccentricity q_max q_min);

sub _fail {
    my ($kind, $arg, $reason) = @_;
    return Math::RiceMath::Geotech::Error->throw(kind => $kind, argument => $arg, reason => $reason);
}

sub _number {
    my ($name, $v) = @_;
    croak "argument $name: a number is needed" if !defined $v || ref $v || !looks_like_number($v);
    return $v + 0;
}

sub _array {
    my ($name, $v) = @_;
    croak "argument $name: an array reference is needed" if ref $v ne 'ARRAY';
    return [map { _number($name, $_) } @{$v}];
}

# Arrays of the same length (one for each column). An empty array is an error of the library.
sub _columns {
    my ($names, $arrays) = @_;
    my @cols = map { _array($names->[$_], $arrays->[$_]) } 0 .. $#{$names};
    for my $i (1 .. $#cols) {
        _fail('Length', $names->[$i], "length differs from $names->[0]") if @{$cols[$i]} != @{$cols[0]};
    }
    _fail('OutOfRange', $names->[0], 'an array with at least one element is needed') if !@{$cols[0]};
    return @cols;
}

# Interleave columns into rows of the C struct.
sub _rows {
    my @cols = @_;
    return pack 'd*', map {
        my $i = $_;
        map { $_->[$i] } @cols
    } 0 .. $#{$cols[0]};
}

sub _call {
    my ($symbol, $types, @args) = @_;
    my $detail = new_detail();
    my $status = fn($symbol, @{$types}, 'opaque')->(@args, addr(\$detail));
    check($status, $detail);
    return;
}

sub _options {
    my ($args, $count) = @_;
    my @a   = @{$args};
    my $opt = @a > $count && ref $a[-1] eq 'HASH' ? pop @a : {};
    croak "$count arguments are needed, not " . scalar(@a) if @a != $count;
    return ($opt, @a);
}

sub layered_vertical_stress {
    my ($settings, @args)      = @_;
    my ($opt, $t, $g, $wd, $z) = _options(\@args, 4);
    my ($tc, $gc)              = _columns([qw(thickness unit_weight)], [$t, $g]);
    my ($tp, $gp)              = (pack('d*', @{$tc}), pack 'd*', @{$gc});
    my $out = "\0" x 24;
    my $s   = $opt->{settings} // $settings->();
    _call(
        'layered_vertical_stress_with',
        [qw(opaque opaque opaque size_t double double opaque)],
        $s->ptr, addr(\$tp), addr(\$gp),
        scalar @{$tc},
        _number('water_depth', $wd),
        _number('z',           $z),
        addr(\$out)
    );
    my %r;
    @r{qw(total pore effective)} = unpack 'd3', $out;
    return \%r;
}

sub equivalent_permeability {
    my ($settings, @args) = @_;
    my ($opt, $t, $k)     = _options(\@args, 2);
    my ($tc, $kc)         = _columns([qw(thickness k)], [$t, $k]);
    my ($tp, $kp)         = (pack('d*', @{$tc}), pack 'd*', @{$kc});
    my $out = "\0" x 16;
    _call('equivalent_permeability', [qw(opaque opaque size_t opaque)], addr(\$tp), addr(\$kp), scalar @{$tc}, addr(\$out));
    my ($along, $across) = unpack 'd2', $out;
    return {along => $along, across => $across};
}

sub rankine_lateral_force {
    my ($settings, @args) = @_;
    my ($opt, @v)         = _options(\@args, 6);
    my @names = qw(k gamma h c surcharge active);
    my @n     = map { _number($names[$_], $v[$_]) } 0 .. 4;
    my $out   = "\0" x 64;
    _call('rankine_lateral_force', [(('double') x 5), 'sint32', 'opaque'], @n, ($v[5] ? 1 : 0), addr(\$out));
    my @f = unpack 'd d d l x4 d d l x4 d', $out;
    return {
        top_pressure    => $f[0],
        bottom_pressure => $f[1],
        force_kept      => $f[2],
        arm_kept        => $f[3] ? $f[4] : undef,
        force_cut       => $f[5],
        arm_cut         => $f[6] ? $f[7] : undef,
    };
}

sub retaining_wall_stability {
    my ($settings, @args) = @_;
    my ($opt, @v)         = _options(\@args, 8);
    my @cols = _columns([qw(vertical horizontal arm_x arm_y)], [@v[0 .. 3]]);
    my $rows = _rows(@cols);
    my @n    = map { _number((qw(b base_friction adhesion passive))[$_ - 4], $v[$_]) } 4 .. 7;
    my $out  = "\0" x 72;
    _call(
        'retaining_wall_stability', [qw(opaque size_t double double double double opaque)],
        addr(\$rows),               scalar @{$cols[0]},
        @n,                         addr(\$out)
    );
    my %r;
    @r{@WALL} = unpack 'd9', $out;
    return \%r;
}

sub terzaghi_bearing_capacity {
    my ($settings, @args) = @_;
    my ($opt, @v)         = _options(\@args, 5);
    my @names = qw(c q gamma b phi);
    my @n     = map { _number($names[$_], $v[$_]) } 0 .. 4;
    my $shape = $opt->{shape} // 'continuous';
    _fail('BadIndex', 'shape', 'continuous, square or circular') if !exists $SHAPE{$shape};
    my ($sh, $ls) = ($SHAPE{$shape}, $opt->{local_shear} ? 1 : 0);
    my $s = $opt->{settings} // $settings->();
    return _terzaghi_uncertain($s, \@n, $sh, $ls, $opt) if defined $opt->{std_dev} || defined $opt->{correlation};
    my $out = "\0" x 80;

    if (defined $opt->{calibration}) {
        my $key = $opt->{calibration};
        _call(
            'terzaghi_bearing_capacity_table',
            [qw(opaque opaque size_t double double double double double sint32 sint32 opaque)],
            $s->ptr, addr(\$key), length $key, @n, $sh, $ls, addr(\$out)
        );
    } else {
        _call(
            'terzaghi_bearing_capacity_with',
            [qw(opaque double double double double double sint32 sint32 opaque)],
            $s->ptr, @n, $sh, $ls, addr(\$out)
        );
    }
    my %r;
    @r{@BEARING} = unpack 'd10', $out;
    return \%r;
}

sub _terzaghi_uncertain {
    my ($s, $n, $sh, $ls, $opt) = @_;
    _fail('Unavailable', 'terzaghi_bearing_capacity', 'a calibration set has no uncertain form') if defined $opt->{calibration};
    my @names = qw(c q gamma b phi);
    my @sd    = (0) x 5;
    if (ref $opt->{std_dev} eq 'HASH') {
        my %known = map { $_ => 1 } @names;
        my ($bad) = grep { !$known{$_} } keys %{$opt->{std_dev}};
        croak "std_dev: no argument named $bad" if defined $bad;
        @sd = map { $opt->{std_dev}{$_} // 0 } @names;
    } elsif (ref $opt->{std_dev} eq 'ARRAY') {
        croak 'std_dev: one number for each argument is needed' if @{$opt->{std_dev}} != 5;
        @sd = @{$opt->{std_dev}};
    } elsif (defined $opt->{std_dev}) {
        croak 'std_dev: an array or a hash is needed';
    }
    my $val = pack 'd*', @{$n};
    my $sds = pack 'd*', @sd;
    my ($corr, $corr_addr) = (q{}, 0);
    if (defined $opt->{correlation}) {
        my @rows = @{$opt->{correlation}};
        croak 'correlation must be a 5x5 matrix' if @rows != 5 || grep { ref $_ ne 'ARRAY' || @{$_} != 5 } @rows;
        $corr      = pack 'd*', map { @{$_} } @rows;
        $corr_addr = addr(\$corr);
    }
    my $out  = "\0" x 56;
    my $grad = "\0" x 40;
    _call(
        'terzaghi_bearing_capacity_propagate',
        [qw(opaque opaque opaque opaque sint32 sint32 opaque opaque)],
        $s->ptr, addr(\$val), addr(\$sds), $corr_addr, $sh, $ls, addr(\$out), addr(\$grad)
    );
    my ($value, $std_dev, $kind, $input) = unpack 'd d l Z32', $out;
    return Math::RiceMath::Geotech::Uncertain->new(
        value    => $value,
        std_dev  => $std_dev,
        warning  => $kind ? {kind => $WARNING{$kind}, input => $input} : undef,
        gradient => [unpack 'd*', $grad],
    );
}

sub _slice_columns {
    my ($v) = @_;
    my @cols = _columns(\@SLICE, [@{$v}[0 .. 5]]);
    return (_rows(@cols), scalar @{$cols[0]});
}

sub fellenius_slices {
    my ($settings, @args) = @_;
    my ($opt,      @v)    = _options(\@args, 6);
    my ($rows,     $n)    = _slice_columns(\@v);
    my $out = "\0" x 8;
    _call('fellenius_slices', [qw(opaque size_t opaque)], addr(\$rows), $n, addr(\$out));
    return unpack 'd', $out;
}

sub bishop_simplified_slices {
    my ($settings, @args) = @_;
    my ($opt,      @v)    = _options(\@args, 6);
    my ($rows,     $n)    = _slice_columns(\@v);
    my $limit = $opt->{max_iterations} // 50;
    my $tol   = $opt->{tolerance}      // 1e-9;
    my $out   = "\0" x 24;
    _call(
        'bishop_simplified_slices', [qw(opaque size_t uint32 double opaque)],
        addr(\$rows),               $n,
        _number('max_iterations', $limit),
        _number('tolerance',      $tol),
        addr(\$out)
    );
    my ($factor, $iterations, $converged, $low) = unpack 'd L l l', $out;
    return {factor => $factor, iterations => $iterations, converged => $converged, low_m_a => $low};
}

sub circle_slices {
    my ($settings, @args) = @_;
    my ($opt, @v)         = _options(\@args, 12);
    my @names = qw(height beta xc yc radius x_left x_right gamma c phi ru);
    my @n     = map { _number($names[$_], $v[$_]) } 0 .. 10;
    my $count = _number('n', $v[11]);
    _fail('OutOfRange', 'n', 'at least one slice is needed') if $count < 1 || $count != int $count;
    my $out = "\0" x (48 * $count);
    _call('circle_slices', [(('double') x 11), 'opaque', 'size_t', 'opaque'], @n, addr(\$out), $count);
    my @flat = unpack 'd*', $out;
    my %r;

    for my $i (0 .. $#SLICE) {
        $r{$SLICE[$i]} = [map { $flat[$_ * 6 + $i] } 0 .. $count - 1];
    }
    return \%r;
}

sub pile_total_capacity {
    my ($settings, @args) = @_;
    my ($opt, $side, $tip) = _options(\@args, 2);
    my ($sc) = _columns(['side'], [$side]);
    my $p    = pack 'd*', @{$sc};
    my $out  = "\0" x 8;
    _call('pile_total_capacity', [qw(opaque size_t double opaque)], addr(\$p), scalar @{$sc}, _number('tip', $tip), addr(\$out));
    return unpack 'd', $out;
}

sub magnitude_scaling_factor_set {
    my ($settings, @args) = @_;
    my ($opt, $m, $key) = _options(\@args, 2);
    croak 'argument set_key: a text is needed' if !defined $key || ref $key;
    my $bytes = $key;
    utf8::encode($bytes);
    my $out = "\0" x 8;
    _call(
        'magnitude_scaling_factor_set',
        [qw(double opaque size_t opaque)],
        _number('m', $m),
        addr(\$bytes), length $bytes,
        addr(\$out)
    );
    return unpack 'd', $out;
}

# Run a function on arrays of the same length; the result is an array reference. The first bad element stops the call.
sub _batch {
    my ($name, $settings, @args) = @_;
    my $spec = $BATCH{$name};
    my ($opt, @arrays) = _options(\@args, scalar @{$spec->{args}});
    my @cols = _columns($spec->{args}, \@arrays);
    my @packed = map { pack 'd*', @{$_} } @cols;
    my $len    = scalar @{$cols[0]};
    my $out    = "\0" x (8 * $len);
    my $bad    = "\0" x 8;
    my $s      = $spec->{settings} ? ($opt->{settings} // $settings->()) : undef;
    _call(
        $name,
        [($spec->{settings} ? 'opaque' : ()), (('opaque') x @cols), 'size_t', 'opaque', 'opaque'],
        ($spec->{settings} ? $s->ptr : ()),
        (map { addr(\$_) } @packed),
        $len, addr(\$out), addr(\$bad)
    );
    return [unpack "d$len", $out];
}

sub critical_hydraulic_gradient_batch { return _batch('critical_hydraulic_gradient_batch', @_) }
sub darcy_velocity_batch              { return _batch('darcy_velocity_batch',              @_) }
sub effective_vertical_stress_batch   { return _batch('effective_vertical_stress_batch',   @_) }
sub mohr_coulomb_shear_strength_batch { return _batch('mohr_coulomb_shear_strength_batch', @_) }
sub unit_weight_dry_batch             { return _batch('unit_weight_dry_batch',             @_) }
sub unit_weight_saturated_batch       { return _batch('unit_weight_saturated_batch',       @_) }
sub void_ratio_from_porosity_batch    { return _batch('void_ratio_from_porosity_batch',    @_) }

# Put each function into the package `$target`; `$settings` gives the default settings object.
sub install {
    my ($target, $settings) = @_;
    for my $name (@NAMES) {
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict)
        my $code = \&{$name};
        *{"${target}::$name"} = sub { return $code->($settings, @_) };
    }
    return;
}

1;
