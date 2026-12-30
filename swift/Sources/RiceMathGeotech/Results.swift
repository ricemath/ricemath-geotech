// DO NOT EDIT: written by tools/gen_swift.py from capi/include/ricemath_geotech.h.
import CRiceMathGeotech

/// The result `bearing` of the library.
public struct Bearing: Sendable, Equatable {
    /// The field `q_ult` of the C struct.
    public var qUlt: Double
    /// The field `term_c` of the C struct.
    public var termC: Double
    /// The field `term_q` of the C struct.
    public var termQ: Double
    /// The field `term_g` of the C struct.
    public var termG: Double
    /// The field `nc` of the C struct.
    public var nc: Double
    /// The field `nq` of the C struct.
    public var nq: Double
    /// The field `ng` of the C struct.
    public var ng: Double
    /// The field `pc` of the C struct.
    public var pc: Double
    /// The field `pq` of the C struct.
    public var pq: Double
    /// The field `pg` of the C struct.
    public var pg: Double

    /// Make the value from its fields.
    public init(qUlt: Double, termC: Double, termQ: Double, termG: Double, nc: Double, nq: Double, ng: Double, pc: Double, pq: Double, pg: Double) {
        self.qUlt = qUlt
        self.termC = termC
        self.termQ = termQ
        self.termG = termG
        self.nc = nc
        self.nq = nq
        self.ng = ng
        self.pc = pc
        self.pq = pq
        self.pg = pg
    }

    var cValue: rm_geotech_bearing { rm_geotech_bearing(q_ult: qUlt, term_c: termC, term_q: termQ, term_g: termG, nc: nc, nq: nq, ng: ng, pc: pc, pq: pq, pg: pg) }

    init(_ raw: rm_geotech_bearing) {
        qUlt = raw.q_ult
        termC = raw.term_c
        termQ = raw.term_q
        termG = raw.term_g
        nc = raw.nc
        nq = raw.nq
        ng = raw.ng
        pc = raw.pc
        pq = raw.pq
        pg = raw.pg
    }
}

/// The result `bishop_outcome` of the library.
public struct BishopOutcome: Sendable, Equatable {
    /// The field `factor` of the C struct.
    public var factor: Double
    /// The field `iterations` of the C struct.
    public var iterations: UInt32
    /// The field `converged` of the C struct.
    public var converged: Bool
    /// The field `low_m_a` of the C struct.
    public var lowMA: Bool

    /// Make the value from its fields.
    public init(factor: Double, iterations: UInt32, converged: Bool, lowMA: Bool) {
        self.factor = factor
        self.iterations = iterations
        self.converged = converged
        self.lowMA = lowMA
    }

    var cValue: rm_geotech_bishop_outcome { rm_geotech_bishop_outcome(factor: factor, iterations: iterations, converged: converged ? 1 : 0, low_m_a: lowMA ? 1 : 0) }

    init(_ raw: rm_geotech_bishop_outcome) {
        factor = raw.factor
        iterations = raw.iterations
        converged = raw.converged != 0
        lowMA = raw.low_m_a != 0
    }
}

/// The result `budget` of the library.
public struct Budget: Sendable, Equatable {
    /// The field `value` of the C struct.
    public var value: Double
    /// The field `from_inputs` of the C struct.
    public var fromInputs: Double
    /// The field `from_settings` of the C struct.
    public var fromSettings: Double
    /// The field `scatter` of the C struct.
    public var scatter: Double
    /// The field `total` of the C struct.
    public var total: Double
    /// The field `warning_kind` of the C struct.
    public var warningKind: Int32
    /// The field `warning_input` of the C struct.
    public var warningInput: String

    init(_ raw: rm_geotech_budget) {
        value = raw.value
        fromInputs = raw.from_inputs
        fromSettings = raw.from_settings
        scatter = raw.scatter
        total = raw.total
        warningKind = raw.warning_kind
        warningInput = Support.text(raw.warning_input)
    }
}

/// The result `earth_pressure_coefficients` of the library.
public struct EarthPressureCoefficients: Sendable, Equatable {
    /// The field `ka` of the C struct.
    public var ka: Double
    /// The field `kp` of the C struct.
    public var kp: Double

    /// Make the value from its fields.
    public init(ka: Double, kp: Double) {
        self.ka = ka
        self.kp = kp
    }

    var cValue: rm_geotech_earth_pressure_coefficients { rm_geotech_earth_pressure_coefficients(ka: ka, kp: kp) }

    init(_ raw: rm_geotech_earth_pressure_coefficients) {
        ka = raw.ka
        kp = raw.kp
    }
}

/// The result `effective_footing_result` of the library.
public struct EffectiveFootingResult: Sendable, Equatable {
    /// The field `b` of the C struct.
    public var b: Double
    /// The field `l` of the C struct.
    public var l: Double

    /// Make the value from its fields.
    public init(b: Double, l: Double) {
        self.b = b
        self.l = l
    }

    var cValue: rm_geotech_effective_footing_result { rm_geotech_effective_footing_result(b: b, l: l) }

    init(_ raw: rm_geotech_effective_footing_result) {
        b = raw.b
        l = raw.l
    }
}

/// The result `equivalent_permeability_result` of the library.
public struct EquivalentPermeabilityResult: Sendable, Equatable {
    /// The field `along` of the C struct.
    public var along: Double
    /// The field `across` of the C struct.
    public var across: Double

    /// Make the value from its fields.
    public init(along: Double, across: Double) {
        self.along = along
        self.across = across
    }

    var cValue: rm_geotech_equivalent_permeability_result { rm_geotech_equivalent_permeability_result(along: along, across: across) }

    init(_ raw: rm_geotech_equivalent_permeability_result) {
        along = raw.along
        across = raw.across
    }
}

/// The result `groundwater_correction` of the library.
public struct GroundwaterCorrection: Sendable, Equatable {
    /// The field `surcharge` of the C struct.
    public var surcharge: Double
    /// The field `weight` of the C struct.
    public var weight: Double

    /// Make the value from its fields.
    public init(surcharge: Double, weight: Double) {
        self.surcharge = surcharge
        self.weight = weight
    }

    var cValue: rm_geotech_groundwater_correction { rm_geotech_groundwater_correction(surcharge: surcharge, weight: weight) }

    init(_ raw: rm_geotech_groundwater_correction) {
        surcharge = raw.surcharge
        weight = raw.weight
    }
}

/// The result `lateral_force` of the library.
public struct LateralForce: Sendable, Equatable {
    /// The field `top_pressure` of the C struct.
    public var topPressure: Double
    /// The field `bottom_pressure` of the C struct.
    public var bottomPressure: Double
    /// The field `force_kept` of the C struct.
    public var forceKept: Double
    /// The field `has_arm_kept` of the C struct.
    public var hasArmKept: Bool
    /// The field `arm_kept` of the C struct.
    public var armKept: Double
    /// The field `force_cut` of the C struct.
    public var forceCut: Double
    /// The field `has_arm_cut` of the C struct.
    public var hasArmCut: Bool
    /// The field `arm_cut` of the C struct.
    public var armCut: Double

    /// Make the value from its fields.
    public init(topPressure: Double, bottomPressure: Double, forceKept: Double, hasArmKept: Bool, armKept: Double, forceCut: Double, hasArmCut: Bool, armCut: Double) {
        self.topPressure = topPressure
        self.bottomPressure = bottomPressure
        self.forceKept = forceKept
        self.hasArmKept = hasArmKept
        self.armKept = armKept
        self.forceCut = forceCut
        self.hasArmCut = hasArmCut
        self.armCut = armCut
    }

    var cValue: rm_geotech_lateral_force { rm_geotech_lateral_force(top_pressure: topPressure, bottom_pressure: bottomPressure, force_kept: forceKept, has_arm_kept: hasArmKept ? 1 : 0, arm_kept: armKept, force_cut: forceCut, has_arm_cut: hasArmCut ? 1 : 0, arm_cut: armCut) }

    init(_ raw: rm_geotech_lateral_force) {
        topPressure = raw.top_pressure
        bottomPressure = raw.bottom_pressure
        forceKept = raw.force_kept
        hasArmKept = raw.has_arm_kept != 0
        armKept = raw.arm_kept
        forceCut = raw.force_cut
        hasArmCut = raw.has_arm_cut != 0
        armCut = raw.arm_cut
    }
}

/// The result `relative_density_result` of the library.
public struct RelativeDensityResult: Sendable, Equatable {
    /// The field `value` of the C struct.
    public var value: Double
    /// The field `outside_limits` of the C struct.
    public var outsideLimits: Bool

    /// Make the value from its fields.
    public init(value: Double, outsideLimits: Bool) {
        self.value = value
        self.outsideLimits = outsideLimits
    }

    var cValue: rm_geotech_relative_density_result { rm_geotech_relative_density_result(value: value, outside_limits: outsideLimits ? 1 : 0) }

    init(_ raw: rm_geotech_relative_density_result) {
        value = raw.value
        outsideLimits = raw.outside_limits != 0
    }
}

/// The result `seepage` of the library.
public struct Seepage: Sendable, Equatable {
    /// The field `velocity` of the C struct.
    public var velocity: Double
    /// The field `flow` of the C struct.
    public var flow: Double
    /// The field `seepage_velocity` of the C struct.
    public var seepageVelocity: Double

    /// Make the value from its fields.
    public init(velocity: Double, flow: Double, seepageVelocity: Double) {
        self.velocity = velocity
        self.flow = flow
        self.seepageVelocity = seepageVelocity
    }

    var cValue: rm_geotech_seepage { rm_geotech_seepage(velocity: velocity, flow: flow, seepage_velocity: seepageVelocity) }

    init(_ raw: rm_geotech_seepage) {
        velocity = raw.velocity
        flow = raw.flow
        seepageVelocity = raw.seepage_velocity
    }
}

/// The result `slice` of the library.
public struct SlipSlice: Sendable, Equatable {
    /// The field `weight` of the C struct.
    public var weight: Double
    /// The field `width` of the C struct.
    public var width: Double
    /// The field `alpha` of the C struct.
    public var alpha: Double
    /// The field `u` of the C struct.
    public var u: Double
    /// The field `c` of the C struct.
    public var c: Double
    /// The field `phi` of the C struct.
    public var phi: Double

    /// Make the value from its fields.
    public init(weight: Double, width: Double, alpha: Double, u: Double, c: Double, phi: Double) {
        self.weight = weight
        self.width = width
        self.alpha = alpha
        self.u = u
        self.c = c
        self.phi = phi
    }

    var cValue: rm_geotech_slice { rm_geotech_slice(weight: weight, width: width, alpha: alpha, u: u, c: c, phi: phi) }

    init(_ raw: rm_geotech_slice) {
        weight = raw.weight
        width = raw.width
        alpha = raw.alpha
        u = raw.u
        c = raw.c
        phi = raw.phi
    }
}

/// The result `stress_profile` of the library.
public struct StressProfile: Sendable, Equatable {
    /// The field `total` of the C struct.
    public var total: Double
    /// The field `pore` of the C struct.
    public var pore: Double
    /// The field `effective` of the C struct.
    public var effective: Double

    /// Make the value from its fields.
    public init(total: Double, pore: Double, effective: Double) {
        self.total = total
        self.pore = pore
        self.effective = effective
    }

    var cValue: rm_geotech_stress_profile { rm_geotech_stress_profile(total: total, pore: pore, effective: effective) }

    init(_ raw: rm_geotech_stress_profile) {
        total = raw.total
        pore = raw.pore
        effective = raw.effective
    }
}

/// The result `unit_weights_result` of the library.
public struct UnitWeightsResult: Sendable, Equatable {
    /// The field `dry` of the C struct.
    public var dry: Double
    /// The field `moist` of the C struct.
    public var moist: Double
    /// The field `saturated` of the C struct.
    public var saturated: Double
    /// The field `buoyant` of the C struct.
    public var buoyant: Double

    /// Make the value from its fields.
    public init(dry: Double, moist: Double, saturated: Double, buoyant: Double) {
        self.dry = dry
        self.moist = moist
        self.saturated = saturated
        self.buoyant = buoyant
    }

    var cValue: rm_geotech_unit_weights_result { rm_geotech_unit_weights_result(dry: dry, moist: moist, saturated: saturated, buoyant: buoyant) }

    init(_ raw: rm_geotech_unit_weights_result) {
        dry = raw.dry
        moist = raw.moist
        saturated = raw.saturated
        buoyant = raw.buoyant
    }
}

/// The result `wall_force` of the library.
public struct WallForce: Sendable, Equatable {
    /// The field `vertical` of the C struct.
    public var vertical: Double
    /// The field `horizontal` of the C struct.
    public var horizontal: Double
    /// The field `arm_x` of the C struct.
    public var armX: Double
    /// The field `arm_y` of the C struct.
    public var armY: Double

    /// Make the value from its fields.
    public init(vertical: Double, horizontal: Double, armX: Double, armY: Double) {
        self.vertical = vertical
        self.horizontal = horizontal
        self.armX = armX
        self.armY = armY
    }

    var cValue: rm_geotech_wall_force { rm_geotech_wall_force(vertical: vertical, horizontal: horizontal, arm_x: armX, arm_y: armY) }

    init(_ raw: rm_geotech_wall_force) {
        vertical = raw.vertical
        horizontal = raw.horizontal
        armX = raw.arm_x
        armY = raw.arm_y
    }
}

/// The result `wall_stability` of the library.
public struct WallStability: Sendable, Equatable {
    /// The field `vertical` of the C struct.
    public var vertical: Double
    /// The field `horizontal` of the C struct.
    public var horizontal: Double
    /// The field `resisting_moment` of the C struct.
    public var resistingMoment: Double
    /// The field `overturning_moment` of the C struct.
    public var overturningMoment: Double
    /// The field `overturning` of the C struct.
    public var overturning: Double
    /// The field `sliding` of the C struct.
    public var sliding: Double
    /// The field `eccentricity` of the C struct.
    public var eccentricity: Double
    /// The field `q_max` of the C struct.
    public var qMax: Double
    /// The field `q_min` of the C struct.
    public var qMin: Double

    /// Make the value from its fields.
    public init(vertical: Double, horizontal: Double, resistingMoment: Double, overturningMoment: Double, overturning: Double, sliding: Double, eccentricity: Double, qMax: Double, qMin: Double) {
        self.vertical = vertical
        self.horizontal = horizontal
        self.resistingMoment = resistingMoment
        self.overturningMoment = overturningMoment
        self.overturning = overturning
        self.sliding = sliding
        self.eccentricity = eccentricity
        self.qMax = qMax
        self.qMin = qMin
    }

    var cValue: rm_geotech_wall_stability { rm_geotech_wall_stability(vertical: vertical, horizontal: horizontal, resisting_moment: resistingMoment, overturning_moment: overturningMoment, overturning: overturning, sliding: sliding, eccentricity: eccentricity, q_max: qMax, q_min: qMin) }

    init(_ raw: rm_geotech_wall_stability) {
        vertical = raw.vertical
        horizontal = raw.horizontal
        resistingMoment = raw.resisting_moment
        overturningMoment = raw.overturning_moment
        overturning = raw.overturning
        sliding = raw.sliding
        eccentricity = raw.eccentricity
        qMax = raw.q_max
        qMin = raw.q_min
    }
}
