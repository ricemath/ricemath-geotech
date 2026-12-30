// DO NOT EDIT: written by tools/gen_swift.py from capi/include/ricemath_geotech.h.
import CRiceMathGeotech

/// One static function for each function of the C library.
public enum Geotech {
    /// The shape argument: a continuous (strip) footing.
    public static let shapeContinuous: Int32 = 0
    /// The shape argument: a square footing.
    public static let shapeSquare: Int32 = 1
    /// The shape argument: a circular footing.
    public static let shapeCircular: Int32 = 2

    /// Void ratio from the porosity for `len` elements.
    public static func voidRatioFromPorosityBatch(porosity: [Double]) throws -> [Double] {
        let rmLen = porosity.count
        var rmOut = [Double](repeating: 0, count: rmLen)
        var rmBad = 0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_void_ratio_from_porosity_batch(porosity, rmLen, &rmOut, &rmBad, &rmDetail)
        try Support.check(rmStatus, rmDetail, badIndex: rmBad)
        return rmOut
    }

    /// Effective vertical stress for `len` elements.
    public static func effectiveVerticalStressBatch(totalStress: [Double], porePressure: [Double]) throws -> [Double] {
        let rmLen = totalStress.count
        try Support.sameLength("totalStress,porePressure", [totalStress.count, porePressure.count])
        var rmOut = [Double](repeating: 0, count: rmLen)
        var rmBad = 0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_effective_vertical_stress_batch(totalStress, porePressure, rmLen, &rmOut, &rmBad, &rmDetail)
        try Support.check(rmStatus, rmDetail, badIndex: rmBad)
        return rmOut
    }

    /// Darcy velocity for `len` elements.
    public static func darcyVelocityBatch(permeability: [Double], gradient: [Double]) throws -> [Double] {
        let rmLen = permeability.count
        try Support.sameLength("permeability,gradient", [permeability.count, gradient.count])
        var rmOut = [Double](repeating: 0, count: rmLen)
        var rmBad = 0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_darcy_velocity_batch(permeability, gradient, rmLen, &rmOut, &rmBad, &rmDetail)
        try Support.check(rmStatus, rmDetail, badIndex: rmBad)
        return rmOut
    }

    /// Critical hydraulic gradient for `len` elements.
    public static func criticalHydraulicGradientBatch(specificGravity: [Double], voidRatio: [Double]) throws -> [Double] {
        let rmLen = specificGravity.count
        try Support.sameLength("specificGravity,voidRatio", [specificGravity.count, voidRatio.count])
        var rmOut = [Double](repeating: 0, count: rmLen)
        var rmBad = 0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_critical_hydraulic_gradient_batch(specificGravity, voidRatio, rmLen, &rmOut, &rmBad, &rmDetail)
        try Support.check(rmStatus, rmDetail, badIndex: rmBad)
        return rmOut
    }

    /// Dry unit weight for `len` elements, with settings.
    public static func unitWeightDryBatch(specificGravity: [Double], voidRatio: [Double]) throws -> [Double] {
        let rmLen = specificGravity.count
        try Support.sameLength("specificGravity,voidRatio", [specificGravity.count, voidRatio.count])
        var rmOut = [Double](repeating: 0, count: rmLen)
        var rmBad = 0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_unit_weight_dry_batch(DefaultSettings.shared.pointer, specificGravity, voidRatio, rmLen, &rmOut, &rmBad, &rmDetail)
        try Support.check(rmStatus, rmDetail, badIndex: rmBad)
        return rmOut
    }

    /// Saturated unit weight for `len` elements, with settings.
    public static func unitWeightSaturatedBatch(specificGravity: [Double], voidRatio: [Double]) throws -> [Double] {
        let rmLen = specificGravity.count
        try Support.sameLength("specificGravity,voidRatio", [specificGravity.count, voidRatio.count])
        var rmOut = [Double](repeating: 0, count: rmLen)
        var rmBad = 0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_unit_weight_saturated_batch(DefaultSettings.shared.pointer, specificGravity, voidRatio, rmLen, &rmOut, &rmBad, &rmDetail)
        try Support.check(rmStatus, rmDetail, badIndex: rmBad)
        return rmOut
    }

    /// Mohr-Coulomb shear strength for `len` elements.
    public static func mohrCoulombShearStrengthBatch(cohesion: [Double], effectiveStress: [Double], frictionAngle: [Double]) throws -> [Double] {
        let rmLen = cohesion.count
        try Support.sameLength("cohesion,effectiveStress,frictionAngle", [cohesion.count, effectiveStress.count, frictionAngle.count])
        var rmOut = [Double](repeating: 0, count: rmLen)
        var rmBad = 0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_mohr_coulomb_shear_strength_batch(cohesion, effectiveStress, frictionAngle, rmLen, &rmOut, &rmBad, &rmDetail)
        try Support.check(rmStatus, rmDetail, badIndex: rmBad)
        return rmOut
    }

    /// Stresses at depth `z` in `n` layers (`thickness` m, `unit_weight` N/m3), water table at `water_depth` m.
    public static func layeredVerticalStress(thickness: [Double], unitWeight: [Double], waterDepth: Double, z: Double) throws -> StressProfile {
        let rmLen = thickness.count
        try Support.sameLength("thickness,unitWeight", [thickness.count, unitWeight.count])
        var rmOut = rm_geotech_stress_profile()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_layered_vertical_stress(thickness, unitWeight, rmLen, waterDepth, z, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return StressProfile(rmOut)
    }

    /// Permeability along and across `n` layers (`thickness` m, `k` m/s).
    public static func equivalentPermeability(thickness: [Double], k: [Double]) throws -> EquivalentPermeabilityResult {
        let rmLen = thickness.count
        try Support.sameLength("thickness,k", [thickness.count, k.count])
        var rmOut = rm_geotech_equivalent_permeability_result()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_equivalent_permeability(thickness, k, rmLen, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return EquivalentPermeabilityResult(rmOut)
    }

    /// Rankine lateral pressures and forces. `active` is 1 for the active state and 0 for the passive state.
    public static func rankineLateralForce(k: Double, gamma: Double, h: Double, c: Double, surcharge: Double, active: Bool) throws -> LateralForce {
        var rmOut = rm_geotech_lateral_force()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_rankine_lateral_force(k, gamma, h, c, surcharge, active ? 1 : 0, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return LateralForce(rmOut)
    }

    /// Stability of a retaining wall from `n` forces, the base width `b` (m), the base friction, the adhesion and the passive force.
    public static func retainingWallStability(forces: [WallForce], b: Double, baseFriction: Double, adhesion: Double, passive: Double) throws -> WallStability {
        let rmLen = forces.count
        let rmForces = forces.map(\.cValue)
        var rmOut = rm_geotech_wall_stability()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_retaining_wall_stability(rmForces, rmLen, b, baseFriction, adhesion, passive, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return WallStability(rmOut)
    }

    /// Terzaghi bearing capacity. `shape` is `RM_GEOTECH_SHAPE_*`; `local_shear` is 0 or 1.
    public static func terzaghiBearingCapacity(c: Double, q: Double, gamma: Double, b: Double, phi: Double, shape: Int32, localShear: Bool) throws -> Bearing {
        var rmOut = rm_geotech_bearing()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_terzaghi_bearing_capacity(c, q, gamma, b, phi, shape, localShear ? 1 : 0, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Bearing(rmOut)
    }

    /// Terzaghi bearing capacity with the settings and a calibration set of Table 5-2 given by its key (a text). An unknown key gives `RM_GEOTECH_ERR_CFG_UNKNOWN_SET`.
    public static func terzaghiBearingCapacityTable(setKey: String, c: Double, q: Double, gamma: Double, b: Double, phi: Double, shape: Int32, localShear: Bool) throws -> Bearing {
        let rmSetKey = Array(setKey.utf8CString)
        var rmOut = rm_geotech_bearing()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_terzaghi_bearing_capacity_table(DefaultSettings.shared.pointer, rmSetKey, rmSetKey.count - 1, c, q, gamma, b, phi, shape, localShear ? 1 : 0, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Bearing(rmOut)
    }

    /// Safety factor of the ordinary method of slices (Fellenius) for `n` slices.
    public static func felleniusSlices(slices: [SlipSlice]) throws -> Double {
        let rmLen = slices.count
        let rmSlices = slices.map(\.cValue)
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_fellenius_slices(rmSlices, rmLen, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// Safety factor of the simplified Bishop method for `n` slices (iteration limit and tolerance).
    public static func bishopSimplifiedSlices(slices: [SlipSlice], maxIterations: UInt32, tolerance: Double) throws -> BishopOutcome {
        let rmLen = slices.count
        let rmSlices = slices.map(\.cValue)
        var rmOut = rm_geotech_bishop_outcome()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_bishop_simplified_slices(rmSlices, rmLen, maxIterations, tolerance, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return BishopOutcome(rmOut)
    }

    /// Cut a circle under a straight slope into `n` slices in the buffer of the caller (angles in rad).
    public static func circleSlices(height: Double, beta: Double, xc: Double, yc: Double, radius: Double, xLeft: Double, xRight: Double, gamma: Double, c: Double, phi: Double, ru: Double, n: Int) throws -> [SlipSlice] {
        var rmOut = [rm_geotech_slice](repeating: rm_geotech_slice(), count: n)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_circle_slices(height, beta, xc, yc, radius, xLeft, xRight, gamma, c, phi, ru, &rmOut, n, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut.map(SlipSlice.init)
    }

    /// Total capacity: the sum of `n` side resistances (N) and the tip resistance (N).
    public static func pileTotalCapacity(side: [Double], tip: Double) throws -> Double {
        let rmLen = side.count
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_pile_total_capacity(side, rmLen, tip, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// Magnitude scaling factor with a named exponent set given by its key (a text). An unknown key gives `RM_GEOTECH_ERR_CFG_UNKNOWN_SET`.
    public static func magnitudeScalingFactorSet(m: Double, setKey: String) throws -> Double {
        let rmSetKey = Array(setKey.utf8CString)
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_magnitude_scaling_factor_set(m, rmSetKey, rmSetKey.count - 1, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// `_u` form of `terzaghi_bearing_capacity`: `shape` is 0 (continuous), 1 (square) or 2 (circular); `local_shear` is 0 or not 0. A friction angle above the table gives the warning `outside_calibration`.
    public static func terzaghiBearingCapacityU(c: Measured, q: Measured, gamma: Measured, b: Measured, phi: Measured, shape: Int32, localShear: Bool) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_terzaghi_bearing_capacity_u(DefaultSettings.shared.pointer, c.c, q.c, gamma.c, b.c, phi.c, shape, localShear ? 1 : 0, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `terzaghi_bearing_capacity`: 5 inputs (c, q, gamma, b, phi); `correlation` has 5x5 numbers row by row or is null; `gradient` has 5 numbers or is null.
    public static func terzaghiBearingCapacityPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil, shape: Int32, localShear: Bool) throws -> Propagated {
        try Support.expectCount("values", values.count, 5)
        try Support.expectCount("stdDevs", stdDevs.count, 5)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 5)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_terzaghi_bearing_capacity_propagate(DefaultSettings.shared.pointer, values, stdDevs, rmCorrelation, shape, localShear ? 1 : 0, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// Void ratio from the porosity.
    public static func voidRatioFromPorosity(porosity: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_void_ratio_from_porosity(porosity, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `voidRatioFromPorosity`: it computes in `Double` and rounds the result.
    public static func voidRatioFromPorosity(porosity: Float) throws -> Float {
        Float(try voidRatioFromPorosity(porosity: Double(porosity)))
    }

    /// Porosity from the void ratio.
    public static func porosityFromVoidRatio(voidRatio: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_porosity_from_void_ratio(voidRatio, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `porosityFromVoidRatio`: it computes in `Double` and rounds the result.
    public static func porosityFromVoidRatio(voidRatio: Float) throws -> Float {
        Float(try porosityFromVoidRatio(voidRatio: Double(voidRatio)))
    }

    /// Void ratio from the void and solid volumes, m3.
    public static func voidRatioFromVolumes(voidVolume: Double, solidVolume: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_void_ratio_from_volumes(voidVolume, solidVolume, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `voidRatioFromVolumes`: it computes in `Double` and rounds the result.
    public static func voidRatioFromVolumes(voidVolume: Float, solidVolume: Float) throws -> Float {
        Float(try voidRatioFromVolumes(voidVolume: Double(voidVolume), solidVolume: Double(solidVolume)))
    }

    /// Porosity from the void and total volumes, m3.
    public static func porosityFromVolumes(voidVolume: Double, totalVolume: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_porosity_from_volumes(voidVolume, totalVolume, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `porosityFromVolumes`: it computes in `Double` and rounds the result.
    public static func porosityFromVolumes(voidVolume: Float, totalVolume: Float) throws -> Float {
        Float(try porosityFromVolumes(voidVolume: Double(voidVolume), totalVolume: Double(totalVolume)))
    }

    /// Degree of saturation from the water and void volumes, m3.
    public static func degreeOfSaturation(waterVolume: Double, voidVolume: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_degree_of_saturation(waterVolume, voidVolume, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `degreeOfSaturation`: it computes in `Double` and rounds the result.
    public static func degreeOfSaturation(waterVolume: Float, voidVolume: Float) throws -> Float {
        Float(try degreeOfSaturation(waterVolume: Double(waterVolume), voidVolume: Double(voidVolume)))
    }

    /// Water content from the water and solid masses, kg.
    public static func waterContent(waterMass: Double, solidMass: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_water_content(waterMass, solidMass, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `waterContent`: it computes in `Double` and rounds the result.
    public static func waterContent(waterMass: Float, solidMass: Float) throws -> Float {
        Float(try waterContent(waterMass: Double(waterMass), solidMass: Double(solidMass)))
    }

    /// Degree of saturation from the water content, specific gravity and void ratio.
    public static func saturationFromWaterContent(waterContent: Double, specificGravity: Double, voidRatio: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_saturation_from_water_content(waterContent, specificGravity, voidRatio, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `saturationFromWaterContent`: it computes in `Double` and rounds the result.
    public static func saturationFromWaterContent(waterContent: Float, specificGravity: Float, voidRatio: Float) throws -> Float {
        Float(try saturationFromWaterContent(waterContent: Double(waterContent), specificGravity: Double(specificGravity), voidRatio: Double(voidRatio)))
    }

    /// Dry unit weight, N/m3.
    public static func unitWeightDry(specificGravity: Double, voidRatio: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_unit_weight_dry(specificGravity, voidRatio, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `unitWeightDry`: it computes in `Double` and rounds the result.
    public static func unitWeightDry(specificGravity: Float, voidRatio: Float) throws -> Float {
        Float(try unitWeightDry(specificGravity: Double(specificGravity), voidRatio: Double(voidRatio)))
    }

    /// Moist unit weight, N/m3.
    public static func unitWeightMoist(specificGravity: Double, voidRatio: Double, saturation: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_unit_weight_moist(specificGravity, voidRatio, saturation, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `unitWeightMoist`: it computes in `Double` and rounds the result.
    public static func unitWeightMoist(specificGravity: Float, voidRatio: Float, saturation: Float) throws -> Float {
        Float(try unitWeightMoist(specificGravity: Double(specificGravity), voidRatio: Double(voidRatio), saturation: Double(saturation)))
    }

    /// Saturated unit weight, N/m3.
    public static func unitWeightSaturated(specificGravity: Double, voidRatio: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_unit_weight_saturated(specificGravity, voidRatio, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `unitWeightSaturated`: it computes in `Double` and rounds the result.
    public static func unitWeightSaturated(specificGravity: Float, voidRatio: Float) throws -> Float {
        Float(try unitWeightSaturated(specificGravity: Double(specificGravity), voidRatio: Double(voidRatio)))
    }

    /// Buoyant unit weight, N/m3.
    public static func unitWeightBuoyant(specificGravity: Double, voidRatio: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_unit_weight_buoyant(specificGravity, voidRatio, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `unitWeightBuoyant`: it computes in `Double` and rounds the result.
    public static func unitWeightBuoyant(specificGravity: Float, voidRatio: Float) throws -> Float {
        Float(try unitWeightBuoyant(specificGravity: Double(specificGravity), voidRatio: Double(voidRatio)))
    }

    /// The four unit weights from Gs, e and S.
    public static func unitWeights(gs: Double, e: Double, s: Double) throws -> UnitWeightsResult {
        var rmOut = rm_geotech_unit_weights_result()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_unit_weights(gs, e, s, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return UnitWeightsResult(rmOut)
    }

    /// Relative density as a number.
    public static func relativeDensityValue(voidRatio: Double, eMax: Double, eMin: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_relative_density_value(voidRatio, eMax, eMin, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `relativeDensityValue`: it computes in `Double` and rounds the result.
    public static func relativeDensityValue(voidRatio: Float, eMax: Float, eMin: Float) throws -> Float {
        Float(try relativeDensityValue(voidRatio: Double(voidRatio), eMax: Double(eMax), eMin: Double(eMin)))
    }

    /// Relative density with the flag for a value outside 0 to 1.
    public static func relativeDensity(e: Double, eMax: Double, eMin: Double) throws -> RelativeDensityResult {
        var rmOut = rm_geotech_relative_density_result()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_relative_density(e, eMax, eMin, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return RelativeDensityResult(rmOut)
    }

    /// Effective vertical stress, Pa.
    public static func effectiveVerticalStress(totalStress: Double, porePressure: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_effective_vertical_stress(totalStress, porePressure, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `effectiveVerticalStress`: it computes in `Double` and rounds the result.
    public static func effectiveVerticalStress(totalStress: Float, porePressure: Float) throws -> Float {
        Float(try effectiveVerticalStress(totalStress: Double(totalStress), porePressure: Double(porePressure)))
    }

    /// Darcy velocity, m/s.
    public static func darcyVelocity(permeability: Double) throws -> Double {
        var rmGradient = [Double](repeating: 0, count: 0)
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_darcy_velocity(permeability, &rmGradient, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `darcyVelocity`: it computes in `Double` and rounds the result.
    public static func darcyVelocity(permeability: Float) throws -> Float {
        Float(try darcyVelocity(permeability: Double(permeability)))
    }

    /// Darcy flow, m3/s.
    public static func darcyFlow(permeability: Double, area: Double) throws -> Double {
        var rmGradient = [Double](repeating: 0, count: 0)
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_darcy_flow(permeability, &rmGradient, area, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `darcyFlow`: it computes in `Double` and rounds the result.
    public static func darcyFlow(permeability: Float, area: Float) throws -> Float {
        Float(try darcyFlow(permeability: Double(permeability), area: Double(area)))
    }

    /// Seepage velocity, m/s.
    public static func seepageVelocity(permeability: Double, porosity: Double) throws -> Double {
        var rmGradient = [Double](repeating: 0, count: 0)
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_seepage_velocity(permeability, &rmGradient, porosity, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `seepageVelocity`: it computes in `Double` and rounds the result.
    public static func seepageVelocity(permeability: Float, porosity: Float) throws -> Float {
        Float(try seepageVelocity(permeability: Double(permeability), porosity: Double(porosity)))
    }

    /// Darcy velocity, flow and seepage velocity.
    public static func darcySeepage(k: Double, i: Double, area: Double, porosity: Double) throws -> Seepage {
        var rmOut = rm_geotech_seepage()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_darcy_seepage(k, i, area, porosity, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Seepage(rmOut)
    }

    /// Critical hydraulic gradient.
    public static func criticalHydraulicGradient(specificGravity: Double, voidRatio: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_critical_hydraulic_gradient(specificGravity, voidRatio, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `criticalHydraulicGradient`: it computes in `Double` and rounds the result.
    public static func criticalHydraulicGradient(specificGravity: Float, voidRatio: Float) throws -> Float {
        Float(try criticalHydraulicGradient(specificGravity: Double(specificGravity), voidRatio: Double(voidRatio)))
    }

    /// Safety factor against the exit gradient.
    public static func exitGradientSafety(criticalGradient: Double, exitGradient: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_exit_gradient_safety(criticalGradient, exitGradient, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `exitGradientSafety`: it computes in `Double` and rounds the result.
    public static func exitGradientSafety(criticalGradient: Float, exitGradient: Float) throws -> Float {
        Float(try exitGradientSafety(criticalGradient: Double(criticalGradient), exitGradient: Double(exitGradient)))
    }

    /// Mohr-Coulomb shear strength, Pa.
    public static func mohrCoulombShearStrength(cohesion: Double, effectiveStress: Double, frictionAngle: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_mohr_coulomb_shear_strength(cohesion, effectiveStress, frictionAngle, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `mohrCoulombShearStrength`: it computes in `Double` and rounds the result.
    public static func mohrCoulombShearStrength(cohesion: Float, effectiveStress: Float, frictionAngle: Float) throws -> Float {
        Float(try mohrCoulombShearStrength(cohesion: Double(cohesion), effectiveStress: Double(effectiveStress), frictionAngle: Double(frictionAngle)))
    }

    /// Mohr-Coulomb safety factor.
    public static func mohrCoulombSafety(majorStress: Double, minorStress: Double, cohesion: Double, frictionAngle: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_mohr_coulomb_safety(majorStress, minorStress, cohesion, frictionAngle, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `mohrCoulombSafety`: it computes in `Double` and rounds the result.
    public static func mohrCoulombSafety(majorStress: Float, minorStress: Float, cohesion: Float, frictionAngle: Float) throws -> Float {
        Float(try mohrCoulombSafety(majorStress: Double(majorStress), minorStress: Double(minorStress), cohesion: Double(cohesion), frictionAngle: Double(frictionAngle)))
    }

    /// Rankine active coefficient (phi and beta in rad).
    public static func rankineKa(phi: Double, beta: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_rankine_ka(phi, beta, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `rankineKa`: it computes in `Double` and rounds the result.
    public static func rankineKa(phi: Float, beta: Float) throws -> Float {
        Float(try rankineKa(phi: Double(phi), beta: Double(beta)))
    }

    /// Rankine passive coefficient (phi and beta in rad).
    public static func rankineKp(phi: Double, beta: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_rankine_kp(phi, beta, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `rankineKp`: it computes in `Double` and rounds the result.
    public static func rankineKp(phi: Float, beta: Float) throws -> Float {
        Float(try rankineKp(phi: Double(phi), beta: Double(beta)))
    }

    /// Rankine active and passive coefficients (phi and beta in rad).
    public static func rankineCoefficients(phi: Double, beta: Double) throws -> EarthPressureCoefficients {
        var rmOut = rm_geotech_earth_pressure_coefficients()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_rankine_coefficients(phi, beta, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return EarthPressureCoefficients(rmOut)
    }

    /// Depth of the tension crack, m.
    public static func rankineTensionCrackDepth(c: Double, gamma: Double, ka: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_rankine_tension_crack_depth(c, gamma, ka, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `rankineTensionCrackDepth`: it computes in `Double` and rounds the result.
    public static func rankineTensionCrackDepth(c: Float, gamma: Float, ka: Float) throws -> Float {
        Float(try rankineTensionCrackDepth(c: Double(c), gamma: Double(gamma), ka: Double(ka)))
    }

    /// Coulomb active coefficient (angles in rad).
    public static func coulombKa(phi: Double, delta: Double, beta: Double, theta: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_coulomb_ka(phi, delta, beta, theta, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `coulombKa`: it computes in `Double` and rounds the result.
    public static func coulombKa(phi: Float, delta: Float, beta: Float, theta: Float) throws -> Float {
        Float(try coulombKa(phi: Double(phi), delta: Double(delta), beta: Double(beta), theta: Double(theta)))
    }

    /// Coulomb passive coefficient (angles in rad).
    public static func coulombKp(phi: Double, delta: Double, beta: Double, theta: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_coulomb_kp(phi, delta, beta, theta, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `coulombKp`: it computes in `Double` and rounds the result.
    public static func coulombKp(phi: Float, delta: Float, beta: Float, theta: Float) throws -> Float {
        Float(try coulombKp(phi: Double(phi), delta: Double(delta), beta: Double(beta), theta: Double(theta)))
    }

    /// Coulomb active and passive coefficients (angles in rad).
    public static func coulombCoefficients(phi: Double, delta: Double, beta: Double, theta: Double) throws -> EarthPressureCoefficients {
        var rmOut = rm_geotech_earth_pressure_coefficients()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_coulomb_coefficients(phi, delta, beta, theta, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return EarthPressureCoefficients(rmOut)
    }

    /// At-rest coefficient from the friction angle (rad) and the OCR.
    public static func atRestCoefficient(phi: Double, ocr: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_at_rest_coefficient(phi, ocr, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `atRestCoefficient`: it computes in `Double` and rounds the result.
    public static func atRestCoefficient(phi: Float, ocr: Float) throws -> Float {
        Float(try atRestCoefficient(phi: Double(phi), ocr: Double(ocr)))
    }

    /// Mononobe-Okabe active coefficient (angles in rad).
    public static func mononobeOkabeKa(phi: Double, delta: Double, beta: Double, theta: Double, kh: Double, kv: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_mononobe_okabe_ka(phi, delta, beta, theta, kh, kv, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `mononobeOkabeKa`: it computes in `Double` and rounds the result.
    public static func mononobeOkabeKa(phi: Float, delta: Float, beta: Float, theta: Float, kh: Float, kv: Float) throws -> Float {
        Float(try mononobeOkabeKa(phi: Double(phi), delta: Double(delta), beta: Double(beta), theta: Double(theta), kh: Double(kh), kv: Double(kv)))
    }

    /// Mononobe-Okabe passive coefficient (angles in rad).
    public static func mononobeOkabeKp(phi: Double, delta: Double, beta: Double, theta: Double, kh: Double, kv: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_mononobe_okabe_kp(phi, delta, beta, theta, kh, kv, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `mononobeOkabeKp`: it computes in `Double` and rounds the result.
    public static func mononobeOkabeKp(phi: Float, delta: Float, beta: Float, theta: Float, kh: Float, kv: Float) throws -> Float {
        Float(try mononobeOkabeKp(phi: Double(phi), delta: Double(delta), beta: Double(beta), theta: Double(theta), kh: Double(kh), kv: Double(kv)))
    }

    /// Mononobe-Okabe active force, N/m.
    public static func mononobeOkabeForce(phi: Double, delta: Double, beta: Double, theta: Double, kh: Double, kv: Double, gamma: Double, h: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_mononobe_okabe_force(phi, delta, beta, theta, kh, kv, gamma, h, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `mononobeOkabeForce`: it computes in `Double` and rounds the result.
    public static func mononobeOkabeForce(phi: Float, delta: Float, beta: Float, theta: Float, kh: Float, kv: Float, gamma: Float, h: Float) throws -> Float {
        Float(try mononobeOkabeForce(phi: Double(phi), delta: Double(delta), beta: Double(beta), theta: Double(theta), kh: Double(kh), kv: Double(kv), gamma: Double(gamma), h: Double(h)))
    }

    /// Safety factor against overturning.
    public static func overturningSafetyFactor(resistingMoment: Double, overturningMoment: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_overturning_safety_factor(resistingMoment, overturningMoment, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `overturningSafetyFactor`: it computes in `Double` and rounds the result.
    public static func overturningSafetyFactor(resistingMoment: Float, overturningMoment: Float) throws -> Float {
        Float(try overturningSafetyFactor(resistingMoment: Double(resistingMoment), overturningMoment: Double(overturningMoment)))
    }

    /// Safety factor against sliding.
    public static func slidingSafetyFactor(vertical: Double, baseFriction: Double, adhesion: Double, b: Double, passive: Double, horizontal: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_sliding_safety_factor(vertical, baseFriction, adhesion, b, passive, horizontal, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `slidingSafetyFactor`: it computes in `Double` and rounds the result.
    public static func slidingSafetyFactor(vertical: Float, baseFriction: Float, adhesion: Float, b: Float, passive: Float, horizontal: Float) throws -> Float {
        Float(try slidingSafetyFactor(vertical: Double(vertical), baseFriction: Double(baseFriction), adhesion: Double(adhesion), b: Double(b), passive: Double(passive), horizontal: Double(horizontal)))
    }

    /// Eccentricity of the base resultant, m.
    public static func eccentricity(b: Double, resistingMoment: Double, overturningMoment: Double, vertical: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_eccentricity(b, resistingMoment, overturningMoment, vertical, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `eccentricity`: it computes in `Double` and rounds the result.
    public static func eccentricity(b: Float, resistingMoment: Float, overturningMoment: Float, vertical: Float) throws -> Float {
        Float(try eccentricity(b: Double(b), resistingMoment: Double(resistingMoment), overturningMoment: Double(overturningMoment), vertical: Double(vertical)))
    }

    /// Largest base pressure, Pa.
    public static func basePressureMax(vertical: Double, b: Double, e: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_base_pressure_max(vertical, b, e, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `basePressureMax`: it computes in `Double` and rounds the result.
    public static func basePressureMax(vertical: Float, b: Float, e: Float) throws -> Float {
        Float(try basePressureMax(vertical: Double(vertical), b: Double(b), e: Double(e)))
    }

    /// Smallest base pressure, Pa.
    public static func basePressureMin(vertical: Double, b: Double, e: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_base_pressure_min(vertical, b, e, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `basePressureMin`: it computes in `Double` and rounds the result.
    public static func basePressureMin(vertical: Float, b: Float, e: Float) throws -> Float {
        Float(try basePressureMin(vertical: Double(vertical), b: Double(b), e: Double(e)))
    }

    /// Meyerhof bearing capacity (theta in rad).
    public static func meyerhofBearingCapacity(c: Double, q: Double, gamma: Double, b: Double, l: Double, df: Double, phi: Double, theta: Double) throws -> Bearing {
        var rmOut = rm_geotech_bearing()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_meyerhof_bearing_capacity(c, q, gamma, b, l, df, phi, theta, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Bearing(rmOut)
    }

    /// Hansen bearing capacity (angles in rad).
    public static func hansenBearingCapacity(c: Double, q: Double, gamma: Double, b: Double, l: Double, df: Double, phi: Double, v: Double, h: Double, ca: Double, eta: Double, beta: Double) throws -> Bearing {
        var rmOut = rm_geotech_bearing()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_hansen_bearing_capacity(c, q, gamma, b, l, df, phi, v, h, ca, eta, beta, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Bearing(rmOut)
    }

    /// General bearing capacity from the factors nc, nq, ng and the shape terms pc, pq, pg.
    public static func generalBearingCapacity(c: Double, q: Double, gamma: Double, b: Double, nc: Double, nq: Double, ng: Double, pc: Double, pq: Double, pg: Double) throws -> Bearing {
        var rmOut = rm_geotech_bearing()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_general_bearing_capacity(c, q, gamma, b, nc, nq, ng, pc, pq, pg, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Bearing(rmOut)
    }

    /// Surcharge and unit weight for a water table at depth dw (m).
    public static func groundwaterBearingCorrection(gamma: Double, gammaSat: Double, df: Double, b: Double, dw: Double) throws -> GroundwaterCorrection {
        var rmOut = rm_geotech_groundwater_correction()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_groundwater_bearing_correction(gamma, gammaSat, df, b, dw, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return GroundwaterCorrection(rmOut)
    }

    /// Effective footing dimensions B - 2 e_b and L - 2 e_l (m).
    public static func effectiveFooting(b: Double, l: Double, eB: Double, eL: Double) throws -> EffectiveFootingResult {
        var rmOut = rm_geotech_effective_footing_result()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_effective_footing(b, l, eB, eL, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return EffectiveFootingResult(rmOut)
    }

    /// Gross factor of safety.
    public static func grossFactorOfSafety(qUlt: Double, qApplied: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_gross_factor_of_safety(qUlt, qApplied, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `grossFactorOfSafety`: it computes in `Double` and rounds the result.
    public static func grossFactorOfSafety(qUlt: Float, qApplied: Float) throws -> Float {
        Float(try grossFactorOfSafety(qUlt: Double(qUlt), qApplied: Double(qApplied)))
    }

    /// Net factor of safety.
    public static func netFactorOfSafety(qUlt: Double, qApplied: Double, q0: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_net_factor_of_safety(qUlt, qApplied, q0, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `netFactorOfSafety`: it computes in `Double` and rounds the result.
    public static func netFactorOfSafety(qUlt: Float, qApplied: Float, q0: Float) throws -> Float {
        Float(try netFactorOfSafety(qUlt: Double(qUlt), qApplied: Double(qApplied), q0: Double(q0)))
    }

    /// Stress under a point load, Pa (load in N; r and z in m).
    public static func pointLoadStress(load: Double, r: Double, z: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_point_load_stress(load, r, z, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `pointLoadStress`: it computes in `Double` and rounds the result.
    public static func pointLoadStress(load: Float, r: Float, z: Float) throws -> Float {
        Float(try pointLoadStress(load: Double(load), r: Double(r), z: Double(z)))
    }

    /// Stress under a line load, Pa (load in N/m; x and z in m).
    public static func lineLoadStress(load: Double, x: Double, z: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_line_load_stress(load, x, z, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `lineLoadStress`: it computes in `Double` and rounds the result.
    public static func lineLoadStress(load: Float, x: Float, z: Float) throws -> Float {
        Float(try lineLoadStress(load: Double(load), x: Double(x), z: Double(z)))
    }

    /// Stress at the distance x from the centre line of a strip of width b, Pa.
    public static func stripLoadStress(q: Double, x: Double, z: Double, b: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_strip_load_stress(q, x, z, b, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `stripLoadStress`: it computes in `Double` and rounds the result.
    public static func stripLoadStress(q: Float, x: Float, z: Float, b: Float) throws -> Float {
        Float(try stripLoadStress(q: Double(q), x: Double(x), z: Double(z), b: Double(b)))
    }

    /// Stress under the centre of a circular load of radius a, Pa.
    public static func circularLoadStress(q: Double, z: Double, a: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_circular_load_stress(q, z, a, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `circularLoadStress`: it computes in `Double` and rounds the result.
    public static func circularLoadStress(q: Float, z: Float, a: Float) throws -> Float {
        Float(try circularLoadStress(q: Double(q), z: Double(z), a: Double(a)))
    }

    /// Stress at the distance r from the centre of a circular load of radius a, Pa.
    public static func circularLoadStressAt(q: Double, z: Double, r: Double, a: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_circular_load_stress_at(q, z, r, a, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `circularLoadStressAt`: it computes in `Double` and rounds the result.
    public static func circularLoadStressAt(q: Float, z: Float, r: Float, a: Float) throws -> Float {
        Float(try circularLoadStressAt(q: Double(q), z: Double(z), r: Double(r), a: Double(a)))
    }

    /// Stress under the corner of a rectangular load b by l, Pa.
    public static func rectangularCornerStress(q: Double, b: Double, l: Double, z: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_rectangular_corner_stress(q, b, l, z, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `rectangularCornerStress`: it computes in `Double` and rounds the result.
    public static func rectangularCornerStress(q: Float, b: Float, l: Float, z: Float) throws -> Float {
        Float(try rectangularCornerStress(q: Double(q), b: Double(b), l: Double(l), z: Double(z)))
    }

    /// Stress under the point (x, y) of a rectangular load b by l, Pa.
    public static func rectangularLoadStress(q: Double, b: Double, l: Double, x: Double, y: Double, z: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_rectangular_load_stress(q, b, l, x, y, z, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `rectangularLoadStress`: it computes in `Double` and rounds the result.
    public static func rectangularLoadStress(q: Float, b: Float, l: Float, x: Float, y: Float, z: Float) throws -> Float {
        Float(try rectangularLoadStress(q: Double(q), b: Double(b), l: Double(l), x: Double(x), y: Double(y), z: Double(z)))
    }

    /// Primary consolidation settlement, m (h in m; sigma0, d_sigma and pc in Pa).
    public static func primaryConsolidationSettlement(h: Double, e0: Double, cc: Double, cr: Double, sigma0: Double, dSigma: Double, pc: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_primary_consolidation_settlement(h, e0, cc, cr, sigma0, dSigma, pc, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `primaryConsolidationSettlement`: it computes in `Double` and rounds the result.
    public static func primaryConsolidationSettlement(h: Float, e0: Float, cc: Float, cr: Float, sigma0: Float, dSigma: Float, pc: Float) throws -> Float {
        Float(try primaryConsolidationSettlement(h: Double(h), e0: Double(e0), cc: Double(cc), cr: Double(cr), sigma0: Double(sigma0), dSigma: Double(dSigma), pc: Double(pc)))
    }

    /// Time factor cv t / h_dr^2 (cv in m2/s, t in s, h_dr in m).
    public static func consolidationTimeFactor(cv: Double, t: Double, hDr: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_consolidation_time_factor(cv, t, hDr, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `consolidationTimeFactor`: it computes in `Double` and rounds the result.
    public static func consolidationTimeFactor(cv: Float, t: Float, hDr: Float) throws -> Float {
        Float(try consolidationTimeFactor(cv: Double(cv), t: Double(t), hDr: Double(hDr)))
    }

    /// Average degree of consolidation from the time factor (Terzaghi series).
    public static func degreeOfConsolidation(tv: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_degree_of_consolidation(tv, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `degreeOfConsolidation`: it computes in `Double` and rounds the result.
    public static func degreeOfConsolidation(tv: Float) throws -> Float {
        Float(try degreeOfConsolidation(tv: Double(tv)))
    }

    /// Time factor from the average degree of consolidation.
    public static func timeFactorFromDegree(u: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_time_factor_from_degree(u, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `timeFactorFromDegree`: it computes in `Double` and rounds the result.
    public static func timeFactorFromDegree(u: Float) throws -> Float {
        Float(try timeFactorFromDegree(u: Double(u)))
    }

    /// Degree of consolidation at the depth ratio z_over_h (0 to 2) and the time factor.
    public static func degreeOfConsolidationAtDepth(zOverH: Double, tv: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_degree_of_consolidation_at_depth(zOverH, tv, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `degreeOfConsolidationAtDepth`: it computes in `Double` and rounds the result.
    public static func degreeOfConsolidationAtDepth(zOverH: Float, tv: Float) throws -> Float {
        Float(try degreeOfConsolidationAtDepth(zOverH: Double(zOverH), tv: Double(tv)))
    }

    /// Degree of consolidation by the two short hand forms.
    public static func degreeOfConsolidationHand(tv: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_degree_of_consolidation_hand(tv, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `degreeOfConsolidationHand`: it computes in `Double` and rounds the result.
    public static func degreeOfConsolidationHand(tv: Float) throws -> Float {
        Float(try degreeOfConsolidationHand(tv: Double(tv)))
    }

    /// Immediate elastic settlement, m (q and es in Pa; b in m).
    public static func immediateElasticSettlement(q: Double, b: Double, es: Double, nu: Double, influence: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_immediate_elastic_settlement(q, b, es, nu, influence, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `immediateElasticSettlement`: it computes in `Double` and rounds the result.
    public static func immediateElasticSettlement(q: Float, b: Float, es: Float, nu: Float, influence: Float) throws -> Float {
        Float(try immediateElasticSettlement(q: Double(q), b: Double(b), es: Double(es), nu: Double(nu), influence: Double(influence)))
    }

    /// Influence factor at the corner of a flexible rectangle on a deep layer.
    public static func cornerInfluenceFactor(lOverB: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_corner_influence_factor(lOverB, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `cornerInfluenceFactor`: it computes in `Double` and rounds the result.
    public static func cornerInfluenceFactor(lOverB: Float) throws -> Float {
        Float(try cornerInfluenceFactor(lOverB: Double(lOverB)))
    }

    /// Influence factor at the centre of a flexible rectangle on a deep layer.
    public static func centreInfluenceFactor(lOverB: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_centre_influence_factor(lOverB, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `centreInfluenceFactor`: it computes in `Double` and rounds the result.
    public static func centreInfluenceFactor(lOverB: Float) throws -> Float {
        Float(try centreInfluenceFactor(lOverB: Double(lOverB)))
    }

    /// Secondary compression settlement, m (h in m; t1 and t2 in the same time unit).
    public static func secondaryCompressionSettlement(cAlpha: Double, eP: Double, h: Double, t1: Double, t2: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_secondary_compression_settlement(cAlpha, eP, h, t1, t2, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `secondaryCompressionSettlement`: it computes in `Double` and rounds the result.
    public static func secondaryCompressionSettlement(cAlpha: Float, eP: Float, h: Float, t1: Float, t2: Float) throws -> Float {
        Float(try secondaryCompressionSettlement(cAlpha: Double(cAlpha), eP: Double(eP), h: Double(h), t1: Double(t1), t2: Double(t2)))
    }

    /// Safety factor of an infinite slope (beta and phi in rad; h in m; gamma in N/m3; c in Pa).
    public static func infiniteSlopeSafety(beta: Double, h: Double, gamma: Double, c: Double, phi: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_infinite_slope_safety(beta, h, gamma, c, phi, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `infiniteSlopeSafety`: it computes in `Double` and rounds the result.
    public static func infiniteSlopeSafety(beta: Float, h: Float, gamma: Float, c: Float, phi: Float) throws -> Float {
        Float(try infiniteSlopeSafety(beta: Double(beta), h: Double(h), gamma: Double(gamma), c: Double(c), phi: Double(phi)))
    }

    /// Safety factor of an infinite slope with a water table at the part m of the depth.
    public static func infiniteSlopeSafetyWater(beta: Double, h: Double, gamma: Double, gammaSat: Double, gammaW: Double, c: Double, phi: Double, m: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_infinite_slope_safety_water(beta, h, gamma, gammaSat, gammaW, c, phi, m, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `infiniteSlopeSafetyWater`: it computes in `Double` and rounds the result.
    public static func infiniteSlopeSafetyWater(beta: Float, h: Float, gamma: Float, gammaSat: Float, gammaW: Float, c: Float, phi: Float, m: Float) throws -> Float {
        Float(try infiniteSlopeSafetyWater(beta: Double(beta), h: Double(h), gamma: Double(gamma), gammaSat: Double(gammaSat), gammaW: Double(gammaW), c: Double(c), phi: Double(phi), m: Double(m)))
    }

    /// Side resistance by the alpha method, N (cu in Pa; p and l in m).
    public static func pileAlphaSide(alpha: Double, cu: Double, p: Double, l: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_pile_alpha_side(alpha, cu, p, l, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `pileAlphaSide`: it computes in `Double` and rounds the result.
    public static func pileAlphaSide(alpha: Float, cu: Float, p: Float, l: Float) throws -> Float {
        Float(try pileAlphaSide(alpha: Double(alpha), cu: Double(cu), p: Double(p), l: Double(l)))
    }

    /// The beta factor from the earth pressure coefficient k and the friction angle delta (rad).
    public static func pileBeta(k: Double, delta: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_pile_beta(k, delta, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `pileBeta`: it computes in `Double` and rounds the result.
    public static func pileBeta(k: Float, delta: Float) throws -> Float {
        Float(try pileBeta(k: Double(k), delta: Double(delta)))
    }

    /// Side resistance by the beta method, N (sigma_v_eff in Pa; p and l in m).
    public static func pileBetaSide(beta: Double, sigmaVEff: Double, p: Double, l: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_pile_beta_side(beta, sigmaVEff, p, l, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `pileBetaSide`: it computes in `Double` and rounds the result.
    public static func pileBetaSide(beta: Float, sigmaVEff: Float, p: Float, l: Float) throws -> Float {
        Float(try pileBetaSide(beta: Double(beta), sigmaVEff: Double(sigmaVEff), p: Double(p), l: Double(l)))
    }

    /// Tip resistance, N (area in m2; c and sigma_v_eff in Pa).
    public static func pileTip(area: Double, c: Double, nc: Double, sigmaVEff: Double, nq: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_pile_tip(area, c, nc, sigmaVEff, nq, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `pileTip`: it computes in `Double` and rounds the result.
    public static func pileTip(area: Float, c: Float, nc: Float, sigmaVEff: Float, nq: Float) throws -> Float {
        Float(try pileTip(area: Double(area), c: Double(c), nc: Double(nc), sigmaVEff: Double(sigmaVEff), nq: Double(nq)))
    }

    /// Allowable load from the ultimate load and the factor of safety.
    public static func pileAllowableLoad(qUlt: Double, fs: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_pile_allowable_load(qUlt, fs, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `pileAllowableLoad`: it computes in `Double` and rounds the result.
    public static func pileAllowableLoad(qUlt: Float, fs: Float) throws -> Float {
        Float(try pileAllowableLoad(qUlt: Double(qUlt), fs: Double(fs)))
    }

    /// The alpha factor from su and the atmospheric pressure pa (both in Pa), Eq. 6-9.
    public static func pileAlphaTransition(su: Double, pa: Double, coefficient: Double, exponent: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_pile_alpha_transition(su, pa, coefficient, exponent, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `pileAlphaTransition`: it computes in `Double` and rounds the result.
    public static func pileAlphaTransition(su: Float, pa: Float, coefficient: Float, exponent: Float) throws -> Float {
        Float(try pileAlphaTransition(su: Double(su), pa: Double(pa), coefficient: Double(coefficient), exponent: Double(exponent)))
    }

    /// Capacity of the block of a pile group, N (b, l and z in m).
    public static func pileBlockCapacity(b: Double, l: Double, z: Double, sideShear: Double, baseResistance: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_pile_block_capacity(b, l, z, sideShear, baseResistance, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `pileBlockCapacity`: it computes in `Double` and rounds the result.
    public static func pileBlockCapacity(b: Float, l: Float, z: Float, sideShear: Float, baseResistance: Float) throws -> Float {
        Float(try pileBlockCapacity(b: Double(b), l: Double(l), z: Double(z), sideShear: Double(sideShear), baseResistance: Double(baseResistance)))
    }

    /// Capacity of a pile group of n piles, N (the smaller of the single piles and the block).
    public static func pileGroupCapacity(n: Double, single: Double, efficiency: Double, block: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_pile_group_capacity(n, single, efficiency, block, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `pileGroupCapacity`: it computes in `Double` and rounds the result.
    public static func pileGroupCapacity(n: Float, single: Float, efficiency: Float, block: Float) throws -> Float {
        Float(try pileGroupCapacity(n: Double(n), single: Double(single), efficiency: Double(efficiency), block: Double(block)))
    }

    /// Cyclic stress ratio (sigma_v and sigma_v_eff in Pa), the default equivalent_stress_fraction.
    public static func cyclicStressRatio(aMaxOverG: Double, sigmaV: Double, sigmaVEff: Double, rD: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_cyclic_stress_ratio(aMaxOverG, sigmaV, sigmaVEff, rD, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `cyclicStressRatio`: it computes in `Double` and rounds the result.
    public static func cyclicStressRatio(aMaxOverG: Float, sigmaV: Float, sigmaVEff: Float, rD: Float) throws -> Float {
        Float(try cyclicStressRatio(aMaxOverG: Double(aMaxOverG), sigmaV: Double(sigmaV), sigmaVEff: Double(sigmaVEff), rD: Double(rD)))
    }

    /// Magnitude scaling factor (M/7.5)^n.
    public static func magnitudeScalingFactor(m: Double, n: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_magnitude_scaling_factor(m, n, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `magnitudeScalingFactor`: it computes in `Double` and rounds the result.
    public static func magnitudeScalingFactor(m: Float, n: Float) throws -> Float {
        Float(try magnitudeScalingFactor(m: Double(m), n: Double(n)))
    }

    /// Factor of safety against liquefaction crr75 msf / csr.
    public static func liquefactionSafety(crr75: Double, msf: Double, csr: Double) throws -> Double {
        var rmOut = 0.0
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_liquefaction_safety(crr75, msf, csr, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return rmOut
    }

    /// The `Float` form of `liquefactionSafety`: it computes in `Double` and rounds the result.
    public static func liquefactionSafety(crr75: Float, msf: Float, csr: Float) throws -> Float {
        Float(try liquefactionSafety(crr75: Double(crr75), msf: Double(msf), csr: Double(csr)))
    }

    /// `_u` form of `soil::void_ratio_from_porosity_u`: a value and a standard deviation for each input.
    public static func voidRatioFromPorosityU(porosity: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_void_ratio_from_porosity_u(porosity.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `soil::void_ratio_from_porosity_propagate`: 1 inputs; `correlation` has 1x1 numbers row by row or is null; `gradient` has 1 numbers or is null.
    public static func voidRatioFromPorosityPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 1)
        try Support.expectCount("stdDevs", stdDevs.count, 1)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 1)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_void_ratio_from_porosity_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `soil::porosity_from_void_ratio_u`: a value and a standard deviation for each input.
    public static func porosityFromVoidRatioU(voidRatio: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_porosity_from_void_ratio_u(voidRatio.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `soil::porosity_from_void_ratio_propagate`: 1 inputs; `correlation` has 1x1 numbers row by row or is null; `gradient` has 1 numbers or is null.
    public static func porosityFromVoidRatioPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 1)
        try Support.expectCount("stdDevs", stdDevs.count, 1)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 1)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_porosity_from_void_ratio_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `soil::void_ratio_from_volumes_u`: a value and a standard deviation for each input.
    public static func voidRatioFromVolumesU(voidVolume: Measured, solidVolume: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_void_ratio_from_volumes_u(voidVolume.c, solidVolume.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `soil::void_ratio_from_volumes_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null.
    public static func voidRatioFromVolumesPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 2)
        try Support.expectCount("stdDevs", stdDevs.count, 2)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 2)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_void_ratio_from_volumes_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `soil::porosity_from_volumes_u`: a value and a standard deviation for each input.
    public static func porosityFromVolumesU(voidVolume: Measured, totalVolume: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_porosity_from_volumes_u(voidVolume.c, totalVolume.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `soil::porosity_from_volumes_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null.
    public static func porosityFromVolumesPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 2)
        try Support.expectCount("stdDevs", stdDevs.count, 2)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 2)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_porosity_from_volumes_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `soil::degree_of_saturation_u`: a value and a standard deviation for each input.
    public static func degreeOfSaturationU(waterVolume: Measured, voidVolume: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_degree_of_saturation_u(waterVolume.c, voidVolume.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `soil::degree_of_saturation_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null.
    public static func degreeOfSaturationPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 2)
        try Support.expectCount("stdDevs", stdDevs.count, 2)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 2)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_degree_of_saturation_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `soil::water_content_u`: a value and a standard deviation for each input.
    public static func waterContentU(waterMass: Measured, solidMass: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_water_content_u(waterMass.c, solidMass.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `soil::water_content_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null.
    public static func waterContentPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 2)
        try Support.expectCount("stdDevs", stdDevs.count, 2)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 2)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_water_content_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `soil::saturation_from_water_content_u`: a value and a standard deviation for each input.
    public static func saturationFromWaterContentU(waterContent: Measured, specificGravity: Measured, voidRatio: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_saturation_from_water_content_u(waterContent.c, specificGravity.c, voidRatio.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `soil::saturation_from_water_content_propagate`: 3 inputs; `correlation` has 3x3 numbers row by row or is null; `gradient` has 3 numbers or is null.
    public static func saturationFromWaterContentPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 3)
        try Support.expectCount("stdDevs", stdDevs.count, 3)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 3)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_saturation_from_water_content_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `soil::relative_density_u`: a value and a standard deviation for each input.
    public static func relativeDensityU(voidRatio: Measured, eMax: Measured, eMin: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_relative_density_u(voidRatio.c, eMax.c, eMin.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `soil::relative_density_propagate`: 3 inputs; `correlation` has 3x3 numbers row by row or is null; `gradient` has 3 numbers or is null.
    public static func relativeDensityPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 3)
        try Support.expectCount("stdDevs", stdDevs.count, 3)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 3)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_relative_density_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `soil::effective_vertical_stress_u`: a value and a standard deviation for each input.
    public static func effectiveVerticalStressU(totalStress: Measured, porePressure: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_effective_vertical_stress_u(totalStress.c, porePressure.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `soil::effective_vertical_stress_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null.
    public static func effectiveVerticalStressPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 2)
        try Support.expectCount("stdDevs", stdDevs.count, 2)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 2)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_effective_vertical_stress_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `soil::darcy_velocity_u`: a value and a standard deviation for each input.
    public static func darcyVelocityU(permeability: Measured) throws -> Uncertain {
        var rmGradient = [Double](repeating: 0, count: 0)
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_darcy_velocity_u(permeability.c, &rmGradient, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `soil::darcy_velocity_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null.
    public static func darcyVelocityPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 2)
        try Support.expectCount("stdDevs", stdDevs.count, 2)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 2)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_darcy_velocity_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `soil::darcy_flow_u`: a value and a standard deviation for each input.
    public static func darcyFlowU(permeability: Measured, area: Measured) throws -> Uncertain {
        var rmGradient = [Double](repeating: 0, count: 0)
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_darcy_flow_u(permeability.c, &rmGradient, area.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `soil::darcy_flow_propagate`: 3 inputs; `correlation` has 3x3 numbers row by row or is null; `gradient` has 3 numbers or is null.
    public static func darcyFlowPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 3)
        try Support.expectCount("stdDevs", stdDevs.count, 3)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 3)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_darcy_flow_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `soil::seepage_velocity_u`: a value and a standard deviation for each input.
    public static func seepageVelocityU(permeability: Measured, porosity: Measured) throws -> Uncertain {
        var rmGradient = [Double](repeating: 0, count: 0)
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_seepage_velocity_u(permeability.c, &rmGradient, porosity.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `soil::seepage_velocity_propagate`: 3 inputs; `correlation` has 3x3 numbers row by row or is null; `gradient` has 3 numbers or is null.
    public static func seepageVelocityPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 3)
        try Support.expectCount("stdDevs", stdDevs.count, 3)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 3)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_seepage_velocity_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `soil::critical_hydraulic_gradient_u`: a value and a standard deviation for each input.
    public static func criticalHydraulicGradientU(specificGravity: Measured, voidRatio: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_critical_hydraulic_gradient_u(specificGravity.c, voidRatio.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `soil::critical_hydraulic_gradient_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null.
    public static func criticalHydraulicGradientPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 2)
        try Support.expectCount("stdDevs", stdDevs.count, 2)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 2)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_critical_hydraulic_gradient_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `soil::exit_gradient_safety_u`: a value and a standard deviation for each input.
    public static func exitGradientSafetyU(criticalGradient: Measured, exitGradient: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_exit_gradient_safety_u(criticalGradient.c, exitGradient.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `soil::exit_gradient_safety_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null.
    public static func exitGradientSafetyPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 2)
        try Support.expectCount("stdDevs", stdDevs.count, 2)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 2)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_exit_gradient_safety_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `soil::mohr_coulomb_shear_strength_u`: a value and a standard deviation for each input.
    public static func mohrCoulombShearStrengthU(cohesion: Measured, effectiveStress: Measured, frictionAngle: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_mohr_coulomb_shear_strength_u(cohesion.c, effectiveStress.c, frictionAngle.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `soil::mohr_coulomb_shear_strength_propagate`: 3 inputs; `correlation` has 3x3 numbers row by row or is null; `gradient` has 3 numbers or is null.
    public static func mohrCoulombShearStrengthPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 3)
        try Support.expectCount("stdDevs", stdDevs.count, 3)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 3)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_mohr_coulomb_shear_strength_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `soil::mohr_coulomb_safety_u`: a value and a standard deviation for each input.
    public static func mohrCoulombSafetyU(majorStress: Measured, minorStress: Measured, cohesion: Measured, frictionAngle: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_mohr_coulomb_safety_u(majorStress.c, minorStress.c, cohesion.c, frictionAngle.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `soil::mohr_coulomb_safety_propagate`: 4 inputs; `correlation` has 4x4 numbers row by row or is null; `gradient` has 4 numbers or is null.
    public static func mohrCoulombSafetyPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 4)
        try Support.expectCount("stdDevs", stdDevs.count, 4)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 4)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_mohr_coulomb_safety_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `wall::rankine_ka_u`: a value and a standard deviation for each input.
    public static func rankineKaU(phi: Measured, beta: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_rankine_ka_u(phi.c, beta.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `wall::rankine_ka_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null.
    public static func rankineKaPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 2)
        try Support.expectCount("stdDevs", stdDevs.count, 2)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 2)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_rankine_ka_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `wall::rankine_kp_u`: a value and a standard deviation for each input.
    public static func rankineKpU(phi: Measured, beta: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_rankine_kp_u(phi.c, beta.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `wall::rankine_kp_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null.
    public static func rankineKpPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 2)
        try Support.expectCount("stdDevs", stdDevs.count, 2)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 2)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_rankine_kp_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `wall::rankine_tension_crack_depth_u`: a value and a standard deviation for each input.
    public static func rankineTensionCrackDepthU(c: Measured, gamma: Measured, ka: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_rankine_tension_crack_depth_u(c.c, gamma.c, ka.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `wall::rankine_tension_crack_depth_propagate`: 3 inputs; `correlation` has 3x3 numbers row by row or is null; `gradient` has 3 numbers or is null.
    public static func rankineTensionCrackDepthPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 3)
        try Support.expectCount("stdDevs", stdDevs.count, 3)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 3)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_rankine_tension_crack_depth_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `wall::coulomb_ka_u`: a value and a standard deviation for each input.
    public static func coulombKaU(phi: Measured, delta: Measured, beta: Measured, theta: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_coulomb_ka_u(phi.c, delta.c, beta.c, theta.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `wall::coulomb_ka_propagate`: 4 inputs; `correlation` has 4x4 numbers row by row or is null; `gradient` has 4 numbers or is null.
    public static func coulombKaPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 4)
        try Support.expectCount("stdDevs", stdDevs.count, 4)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 4)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_coulomb_ka_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `wall::coulomb_kp_u`: a value and a standard deviation for each input.
    public static func coulombKpU(phi: Measured, delta: Measured, beta: Measured, theta: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_coulomb_kp_u(phi.c, delta.c, beta.c, theta.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `wall::coulomb_kp_propagate`: 4 inputs; `correlation` has 4x4 numbers row by row or is null; `gradient` has 4 numbers or is null.
    public static func coulombKpPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 4)
        try Support.expectCount("stdDevs", stdDevs.count, 4)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 4)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_coulomb_kp_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `wall::at_rest_coefficient_u`: a value and a standard deviation for each input.
    public static func atRestCoefficientU(phi: Measured, ocr: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_at_rest_coefficient_u(phi.c, ocr.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `wall::at_rest_coefficient_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null.
    public static func atRestCoefficientPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 2)
        try Support.expectCount("stdDevs", stdDevs.count, 2)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 2)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_at_rest_coefficient_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `wall::mononobe_okabe_ka_u`: a value and a standard deviation for each input.
    public static func mononobeOkabeKaU(phi: Measured, delta: Measured, beta: Measured, theta: Measured, kh: Measured, kv: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_mononobe_okabe_ka_u(phi.c, delta.c, beta.c, theta.c, kh.c, kv.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `wall::mononobe_okabe_ka_propagate`: 6 inputs; `correlation` has 6x6 numbers row by row or is null; `gradient` has 6 numbers or is null.
    public static func mononobeOkabeKaPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 6)
        try Support.expectCount("stdDevs", stdDevs.count, 6)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 6)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_mononobe_okabe_ka_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `wall::mononobe_okabe_kp_u`: a value and a standard deviation for each input.
    public static func mononobeOkabeKpU(phi: Measured, delta: Measured, beta: Measured, theta: Measured, kh: Measured, kv: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_mononobe_okabe_kp_u(phi.c, delta.c, beta.c, theta.c, kh.c, kv.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `wall::mononobe_okabe_kp_propagate`: 6 inputs; `correlation` has 6x6 numbers row by row or is null; `gradient` has 6 numbers or is null.
    public static func mononobeOkabeKpPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 6)
        try Support.expectCount("stdDevs", stdDevs.count, 6)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 6)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_mononobe_okabe_kp_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `wall::mononobe_okabe_force_u`: a value and a standard deviation for each input.
    public static func mononobeOkabeForceU(phi: Measured, delta: Measured, beta: Measured, theta: Measured, kh: Measured, kv: Measured, gamma: Measured, h: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_mononobe_okabe_force_u(phi.c, delta.c, beta.c, theta.c, kh.c, kv.c, gamma.c, h.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `wall::mononobe_okabe_force_propagate`: 8 inputs; `correlation` has 8x8 numbers row by row or is null; `gradient` has 8 numbers or is null.
    public static func mononobeOkabeForcePropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 8)
        try Support.expectCount("stdDevs", stdDevs.count, 8)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 8)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_mononobe_okabe_force_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `wall::overturning_safety_factor_u`: a value and a standard deviation for each input.
    public static func overturningSafetyFactorU(resistingMoment: Measured, overturningMoment: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_overturning_safety_factor_u(resistingMoment.c, overturningMoment.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `wall::overturning_safety_factor_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null.
    public static func overturningSafetyFactorPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 2)
        try Support.expectCount("stdDevs", stdDevs.count, 2)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 2)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_overturning_safety_factor_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `wall::sliding_safety_factor_u`: a value and a standard deviation for each input.
    public static func slidingSafetyFactorU(vertical: Measured, baseFriction: Measured, adhesion: Measured, b: Measured, passive: Measured, horizontal: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_sliding_safety_factor_u(vertical.c, baseFriction.c, adhesion.c, b.c, passive.c, horizontal.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `wall::sliding_safety_factor_propagate`: 6 inputs; `correlation` has 6x6 numbers row by row or is null; `gradient` has 6 numbers or is null.
    public static func slidingSafetyFactorPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 6)
        try Support.expectCount("stdDevs", stdDevs.count, 6)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 6)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_sliding_safety_factor_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `wall::eccentricity_u`: a value and a standard deviation for each input.
    public static func eccentricityU(b: Measured, resistingMoment: Measured, overturningMoment: Measured, vertical: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_eccentricity_u(b.c, resistingMoment.c, overturningMoment.c, vertical.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `wall::eccentricity_propagate`: 4 inputs; `correlation` has 4x4 numbers row by row or is null; `gradient` has 4 numbers or is null.
    public static func eccentricityPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 4)
        try Support.expectCount("stdDevs", stdDevs.count, 4)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 4)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_eccentricity_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `wall::base_pressure_max_u`: a value and a standard deviation for each input.
    public static func basePressureMaxU(vertical: Measured, b: Measured, e: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_base_pressure_max_u(vertical.c, b.c, e.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `wall::base_pressure_max_propagate`: 3 inputs; `correlation` has 3x3 numbers row by row or is null; `gradient` has 3 numbers or is null.
    public static func basePressureMaxPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 3)
        try Support.expectCount("stdDevs", stdDevs.count, 3)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 3)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_base_pressure_max_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `wall::base_pressure_min_u`: a value and a standard deviation for each input.
    public static func basePressureMinU(vertical: Measured, b: Measured, e: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_base_pressure_min_u(vertical.c, b.c, e.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `wall::base_pressure_min_propagate`: 3 inputs; `correlation` has 3x3 numbers row by row or is null; `gradient` has 3 numbers or is null.
    public static func basePressureMinPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 3)
        try Support.expectCount("stdDevs", stdDevs.count, 3)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 3)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_base_pressure_min_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `settlement::point_load_stress_u`: a value and a standard deviation for each input.
    public static func pointLoadStressU(load: Measured, r: Measured, z: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_point_load_stress_u(load.c, r.c, z.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `settlement::point_load_stress_propagate`: 3 inputs; `correlation` has 3x3 numbers row by row or is null; `gradient` has 3 numbers or is null.
    public static func pointLoadStressPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 3)
        try Support.expectCount("stdDevs", stdDevs.count, 3)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 3)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_point_load_stress_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `settlement::line_load_stress_u`: a value and a standard deviation for each input.
    public static func lineLoadStressU(load: Measured, x: Measured, z: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_line_load_stress_u(load.c, x.c, z.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `settlement::line_load_stress_propagate`: 3 inputs; `correlation` has 3x3 numbers row by row or is null; `gradient` has 3 numbers or is null.
    public static func lineLoadStressPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 3)
        try Support.expectCount("stdDevs", stdDevs.count, 3)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 3)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_line_load_stress_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `settlement::strip_load_stress_u`: a value and a standard deviation for each input.
    public static func stripLoadStressU(q: Measured, x: Measured, z: Measured, b: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_strip_load_stress_u(q.c, x.c, z.c, b.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `settlement::strip_load_stress_propagate`: 4 inputs; `correlation` has 4x4 numbers row by row or is null; `gradient` has 4 numbers or is null.
    public static func stripLoadStressPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 4)
        try Support.expectCount("stdDevs", stdDevs.count, 4)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 4)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_strip_load_stress_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `settlement::circular_load_stress_u`: a value and a standard deviation for each input.
    public static func circularLoadStressU(q: Measured, z: Measured, a: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_circular_load_stress_u(q.c, z.c, a.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `settlement::circular_load_stress_propagate`: 3 inputs; `correlation` has 3x3 numbers row by row or is null; `gradient` has 3 numbers or is null.
    public static func circularLoadStressPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 3)
        try Support.expectCount("stdDevs", stdDevs.count, 3)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 3)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_circular_load_stress_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `settlement::circular_load_stress_at_u`: a value and a standard deviation for each input.
    public static func circularLoadStressAtU(q: Measured, z: Measured, r: Measured, a: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_circular_load_stress_at_u(q.c, z.c, r.c, a.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `settlement::circular_load_stress_at_propagate`: 4 inputs; `correlation` has 4x4 numbers row by row or is null; `gradient` has 4 numbers or is null.
    public static func circularLoadStressAtPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 4)
        try Support.expectCount("stdDevs", stdDevs.count, 4)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 4)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_circular_load_stress_at_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `settlement::rectangular_corner_stress_u`: a value and a standard deviation for each input.
    public static func rectangularCornerStressU(q: Measured, b: Measured, l: Measured, z: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_rectangular_corner_stress_u(q.c, b.c, l.c, z.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `settlement::rectangular_corner_stress_propagate`: 4 inputs; `correlation` has 4x4 numbers row by row or is null; `gradient` has 4 numbers or is null.
    public static func rectangularCornerStressPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 4)
        try Support.expectCount("stdDevs", stdDevs.count, 4)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 4)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_rectangular_corner_stress_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `settlement::rectangular_load_stress_u`: a value and a standard deviation for each input.
    public static func rectangularLoadStressU(q: Measured, b: Measured, l: Measured, x: Measured, y: Measured, z: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_rectangular_load_stress_u(q.c, b.c, l.c, x.c, y.c, z.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `settlement::rectangular_load_stress_propagate`: 6 inputs; `correlation` has 6x6 numbers row by row or is null; `gradient` has 6 numbers or is null.
    public static func rectangularLoadStressPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 6)
        try Support.expectCount("stdDevs", stdDevs.count, 6)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 6)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_rectangular_load_stress_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `settlement::primary_consolidation_settlement_u`: a value and a standard deviation for each input.
    public static func primaryConsolidationSettlementU(h: Measured, e0: Measured, cc: Measured, cr: Measured, sigma0: Measured, dSigma: Measured, pc: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_primary_consolidation_settlement_u(h.c, e0.c, cc.c, cr.c, sigma0.c, dSigma.c, pc.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `settlement::primary_consolidation_settlement_propagate`: 7 inputs; `correlation` has 7x7 numbers row by row or is null; `gradient` has 7 numbers or is null.
    public static func primaryConsolidationSettlementPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 7)
        try Support.expectCount("stdDevs", stdDevs.count, 7)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 7)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_primary_consolidation_settlement_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `settlement::consolidation_time_factor_u`: a value and a standard deviation for each input.
    public static func consolidationTimeFactorU(cv: Measured, t: Measured, hDr: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_consolidation_time_factor_u(cv.c, t.c, hDr.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `settlement::consolidation_time_factor_propagate`: 3 inputs; `correlation` has 3x3 numbers row by row or is null; `gradient` has 3 numbers or is null.
    public static func consolidationTimeFactorPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 3)
        try Support.expectCount("stdDevs", stdDevs.count, 3)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 3)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_consolidation_time_factor_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `settlement::degree_of_consolidation_u`: a value and a standard deviation for each input.
    public static func degreeOfConsolidationU(tv: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_degree_of_consolidation_u(tv.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `settlement::degree_of_consolidation_propagate`: 1 inputs; `correlation` has 1x1 numbers row by row or is null; `gradient` has 1 numbers or is null.
    public static func degreeOfConsolidationPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 1)
        try Support.expectCount("stdDevs", stdDevs.count, 1)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 1)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_degree_of_consolidation_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `settlement::time_factor_from_degree_u`: a value and a standard deviation for each input.
    public static func timeFactorFromDegreeU(u: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_time_factor_from_degree_u(u.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `settlement::time_factor_from_degree_propagate`: 1 inputs; `correlation` has 1x1 numbers row by row or is null; `gradient` has 1 numbers or is null.
    public static func timeFactorFromDegreePropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 1)
        try Support.expectCount("stdDevs", stdDevs.count, 1)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 1)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_time_factor_from_degree_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `settlement::degree_of_consolidation_at_depth_u`: a value and a standard deviation for each input.
    public static func degreeOfConsolidationAtDepthU(zOverH: Measured, tv: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_degree_of_consolidation_at_depth_u(zOverH.c, tv.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `settlement::degree_of_consolidation_at_depth_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null.
    public static func degreeOfConsolidationAtDepthPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 2)
        try Support.expectCount("stdDevs", stdDevs.count, 2)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 2)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_degree_of_consolidation_at_depth_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `settlement::degree_of_consolidation_hand_u`: a value and a standard deviation for each input.
    public static func degreeOfConsolidationHandU(tv: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_degree_of_consolidation_hand_u(tv.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `settlement::degree_of_consolidation_hand_propagate`: 1 inputs; `correlation` has 1x1 numbers row by row or is null; `gradient` has 1 numbers or is null.
    public static func degreeOfConsolidationHandPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 1)
        try Support.expectCount("stdDevs", stdDevs.count, 1)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 1)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_degree_of_consolidation_hand_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `settlement::immediate_elastic_settlement_u`: a value and a standard deviation for each input.
    public static func immediateElasticSettlementU(q: Measured, b: Measured, es: Measured, nu: Measured, influence: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_immediate_elastic_settlement_u(q.c, b.c, es.c, nu.c, influence.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `settlement::immediate_elastic_settlement_propagate`: 5 inputs; `correlation` has 5x5 numbers row by row or is null; `gradient` has 5 numbers or is null.
    public static func immediateElasticSettlementPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 5)
        try Support.expectCount("stdDevs", stdDevs.count, 5)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 5)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_immediate_elastic_settlement_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `settlement::corner_influence_factor_u`: a value and a standard deviation for each input.
    public static func cornerInfluenceFactorU(lOverB: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_corner_influence_factor_u(lOverB.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `settlement::corner_influence_factor_propagate`: 1 inputs; `correlation` has 1x1 numbers row by row or is null; `gradient` has 1 numbers or is null.
    public static func cornerInfluenceFactorPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 1)
        try Support.expectCount("stdDevs", stdDevs.count, 1)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 1)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_corner_influence_factor_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `settlement::centre_influence_factor_u`: a value and a standard deviation for each input.
    public static func centreInfluenceFactorU(lOverB: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_centre_influence_factor_u(lOverB.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `settlement::centre_influence_factor_propagate`: 1 inputs; `correlation` has 1x1 numbers row by row or is null; `gradient` has 1 numbers or is null.
    public static func centreInfluenceFactorPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 1)
        try Support.expectCount("stdDevs", stdDevs.count, 1)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 1)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_centre_influence_factor_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `settlement::secondary_compression_settlement_u`: a value and a standard deviation for each input.
    public static func secondaryCompressionSettlementU(cAlpha: Measured, eP: Measured, h: Measured, t1: Measured, t2: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_secondary_compression_settlement_u(cAlpha.c, eP.c, h.c, t1.c, t2.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `settlement::secondary_compression_settlement_propagate`: 5 inputs; `correlation` has 5x5 numbers row by row or is null; `gradient` has 5 numbers or is null.
    public static func secondaryCompressionSettlementPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 5)
        try Support.expectCount("stdDevs", stdDevs.count, 5)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 5)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_secondary_compression_settlement_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `slope::infinite_slope_safety_u`: a value and a standard deviation for each input.
    public static func infiniteSlopeSafetyU(beta: Measured, h: Measured, gamma: Measured, c: Measured, phi: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_infinite_slope_safety_u(beta.c, h.c, gamma.c, c.c, phi.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `slope::infinite_slope_safety_propagate`: 5 inputs; `correlation` has 5x5 numbers row by row or is null; `gradient` has 5 numbers or is null.
    public static func infiniteSlopeSafetyPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 5)
        try Support.expectCount("stdDevs", stdDevs.count, 5)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 5)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_infinite_slope_safety_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `slope::infinite_slope_safety_water_u`: a value and a standard deviation for each input.
    public static func infiniteSlopeSafetyWaterU(beta: Measured, h: Measured, gamma: Measured, gammaSat: Measured, gammaW: Measured, c: Measured, phi: Measured, m: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_infinite_slope_safety_water_u(beta.c, h.c, gamma.c, gammaSat.c, gammaW.c, c.c, phi.c, m.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `slope::infinite_slope_safety_water_propagate`: 8 inputs; `correlation` has 8x8 numbers row by row or is null; `gradient` has 8 numbers or is null.
    public static func infiniteSlopeSafetyWaterPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 8)
        try Support.expectCount("stdDevs", stdDevs.count, 8)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 8)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_infinite_slope_safety_water_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `pile::pile_alpha_side_u`: a value and a standard deviation for each input.
    public static func pileAlphaSideU(alpha: Measured, cu: Measured, p: Measured, l: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_pile_alpha_side_u(alpha.c, cu.c, p.c, l.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `pile::pile_alpha_side_propagate`: 4 inputs; `correlation` has 4x4 numbers row by row or is null; `gradient` has 4 numbers or is null.
    public static func pileAlphaSidePropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 4)
        try Support.expectCount("stdDevs", stdDevs.count, 4)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 4)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_pile_alpha_side_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `pile::pile_beta_u`: a value and a standard deviation for each input.
    public static func pileBetaU(k: Measured, delta: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_pile_beta_u(k.c, delta.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `pile::pile_beta_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null.
    public static func pileBetaPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 2)
        try Support.expectCount("stdDevs", stdDevs.count, 2)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 2)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_pile_beta_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `pile::pile_beta_side_u`: a value and a standard deviation for each input.
    public static func pileBetaSideU(beta: Measured, sigmaVEff: Measured, p: Measured, l: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_pile_beta_side_u(beta.c, sigmaVEff.c, p.c, l.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `pile::pile_beta_side_propagate`: 4 inputs; `correlation` has 4x4 numbers row by row or is null; `gradient` has 4 numbers or is null.
    public static func pileBetaSidePropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 4)
        try Support.expectCount("stdDevs", stdDevs.count, 4)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 4)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_pile_beta_side_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `pile::pile_tip_u`: a value and a standard deviation for each input.
    public static func pileTipU(area: Measured, c: Measured, nc: Measured, sigmaVEff: Measured, nq: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_pile_tip_u(area.c, c.c, nc.c, sigmaVEff.c, nq.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `pile::pile_tip_propagate`: 5 inputs; `correlation` has 5x5 numbers row by row or is null; `gradient` has 5 numbers or is null.
    public static func pileTipPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 5)
        try Support.expectCount("stdDevs", stdDevs.count, 5)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 5)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_pile_tip_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `pile::pile_allowable_load_u`: a value and a standard deviation for each input.
    public static func pileAllowableLoadU(qUlt: Measured, fs: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_pile_allowable_load_u(qUlt.c, fs.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `pile::pile_allowable_load_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null.
    public static func pileAllowableLoadPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 2)
        try Support.expectCount("stdDevs", stdDevs.count, 2)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 2)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_pile_allowable_load_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `pile::pile_alpha_transition_u`: a value and a standard deviation for each input.
    public static func pileAlphaTransitionU(su: Measured, pa: Measured, coefficient: Measured, exponent: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_pile_alpha_transition_u(su.c, pa.c, coefficient.c, exponent.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `pile::pile_alpha_transition_propagate`: 4 inputs; `correlation` has 4x4 numbers row by row or is null; `gradient` has 4 numbers or is null.
    public static func pileAlphaTransitionPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 4)
        try Support.expectCount("stdDevs", stdDevs.count, 4)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 4)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_pile_alpha_transition_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `pile::pile_block_capacity_u`: a value and a standard deviation for each input.
    public static func pileBlockCapacityU(b: Measured, l: Measured, z: Measured, sideShear: Measured, baseResistance: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_pile_block_capacity_u(b.c, l.c, z.c, sideShear.c, baseResistance.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `pile::pile_block_capacity_propagate`: 5 inputs; `correlation` has 5x5 numbers row by row or is null; `gradient` has 5 numbers or is null.
    public static func pileBlockCapacityPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 5)
        try Support.expectCount("stdDevs", stdDevs.count, 5)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 5)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_pile_block_capacity_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `pile::pile_group_capacity_u`: a value and a standard deviation for each input.
    public static func pileGroupCapacityU(n: Measured, single: Measured, efficiency: Measured, block: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_pile_group_capacity_u(n.c, single.c, efficiency.c, block.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `pile::pile_group_capacity_propagate`: 4 inputs; `correlation` has 4x4 numbers row by row or is null; `gradient` has 4 numbers or is null.
    public static func pileGroupCapacityPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 4)
        try Support.expectCount("stdDevs", stdDevs.count, 4)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 4)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_pile_group_capacity_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `liquefaction::magnitude_scaling_factor_u`: a value and a standard deviation for each input.
    public static func magnitudeScalingFactorU(m: Measured, n: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_magnitude_scaling_factor_u(m.c, n.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `liquefaction::magnitude_scaling_factor_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null.
    public static func magnitudeScalingFactorPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 2)
        try Support.expectCount("stdDevs", stdDevs.count, 2)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 2)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_magnitude_scaling_factor_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `liquefaction::liquefaction_safety_u`: a value and a standard deviation for each input.
    public static func liquefactionSafetyU(crr75: Measured, msf: Measured, csr: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_liquefaction_safety_u(crr75.c, msf.c, csr.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `liquefaction::liquefaction_safety_propagate`: 3 inputs; `correlation` has 3x3 numbers row by row or is null; `gradient` has 3 numbers or is null.
    public static func liquefactionSafetyPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 3)
        try Support.expectCount("stdDevs", stdDevs.count, 3)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 3)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_liquefaction_safety_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `bearing::meyerhof_bearing_capacity_u`: a value and a standard deviation for each input.
    public static func meyerhofBearingCapacityU(c: Measured, q: Measured, gamma: Measured, b: Measured, l: Measured, df: Measured, phi: Measured, theta: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_meyerhof_bearing_capacity_u(c.c, q.c, gamma.c, b.c, l.c, df.c, phi.c, theta.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `bearing::meyerhof_bearing_capacity_propagate`: 8 inputs; `correlation` has 8x8 numbers row by row or is null; `gradient` has 8 numbers or is null.
    public static func meyerhofBearingCapacityPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 8)
        try Support.expectCount("stdDevs", stdDevs.count, 8)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 8)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_meyerhof_bearing_capacity_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `bearing::hansen_bearing_capacity_u`: a value and a standard deviation for each input.
    public static func hansenBearingCapacityU(c: Measured, q: Measured, gamma: Measured, b: Measured, l: Measured, df: Measured, phi: Measured, v: Measured, h: Measured, ca: Measured, eta: Measured, beta: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_hansen_bearing_capacity_u(c.c, q.c, gamma.c, b.c, l.c, df.c, phi.c, v.c, h.c, ca.c, eta.c, beta.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `bearing::hansen_bearing_capacity_propagate`: 12 inputs; `correlation` has 12x12 numbers row by row or is null; `gradient` has 12 numbers or is null.
    public static func hansenBearingCapacityPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 12)
        try Support.expectCount("stdDevs", stdDevs.count, 12)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 12)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_hansen_bearing_capacity_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `bearing::general_bearing_capacity_u`: a value and a standard deviation for each input.
    public static func generalBearingCapacityU(c: Measured, q: Measured, gamma: Measured, b: Measured, nc: Measured, nq: Measured, ng: Measured, pc: Measured, pq: Measured, pg: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_general_bearing_capacity_u(c.c, q.c, gamma.c, b.c, nc.c, nq.c, ng.c, pc.c, pq.c, pg.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `bearing::general_bearing_capacity_propagate`: 10 inputs; `correlation` has 10x10 numbers row by row or is null; `gradient` has 10 numbers or is null.
    public static func generalBearingCapacityPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 10)
        try Support.expectCount("stdDevs", stdDevs.count, 10)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 10)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_general_bearing_capacity_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `bearing::gross_factor_of_safety_u`: a value and a standard deviation for each input.
    public static func grossFactorOfSafetyU(qUlt: Measured, qApplied: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_gross_factor_of_safety_u(qUlt.c, qApplied.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `bearing::gross_factor_of_safety_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null.
    public static func grossFactorOfSafetyPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 2)
        try Support.expectCount("stdDevs", stdDevs.count, 2)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 2)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_gross_factor_of_safety_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `bearing::net_factor_of_safety_u`: a value and a standard deviation for each input.
    public static func netFactorOfSafetyU(qUlt: Measured, qApplied: Measured, q0: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_net_factor_of_safety_u(qUlt.c, qApplied.c, q0.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `bearing::net_factor_of_safety_propagate`: 3 inputs; `correlation` has 3x3 numbers row by row or is null; `gradient` has 3 numbers or is null.
    public static func netFactorOfSafetyPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 3)
        try Support.expectCount("stdDevs", stdDevs.count, 3)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 3)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_net_factor_of_safety_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `soil::unit_weight_dry_u`: a value and a standard deviation for each input.
    public static func unitWeightDryU(specificGravity: Measured, voidRatio: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_unit_weight_dry_u(DefaultSettings.shared.pointer, specificGravity.c, voidRatio.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `soil::unit_weight_dry_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null.
    public static func unitWeightDryPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 2)
        try Support.expectCount("stdDevs", stdDevs.count, 2)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 2)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_unit_weight_dry_propagate(DefaultSettings.shared.pointer, values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `soil::unit_weight_moist_u`: a value and a standard deviation for each input.
    public static func unitWeightMoistU(specificGravity: Measured, voidRatio: Measured, saturation: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_unit_weight_moist_u(DefaultSettings.shared.pointer, specificGravity.c, voidRatio.c, saturation.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `soil::unit_weight_moist_propagate`: 3 inputs; `correlation` has 3x3 numbers row by row or is null; `gradient` has 3 numbers or is null.
    public static func unitWeightMoistPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 3)
        try Support.expectCount("stdDevs", stdDevs.count, 3)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 3)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_unit_weight_moist_propagate(DefaultSettings.shared.pointer, values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `soil::unit_weight_saturated_u`: a value and a standard deviation for each input.
    public static func unitWeightSaturatedU(specificGravity: Measured, voidRatio: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_unit_weight_saturated_u(DefaultSettings.shared.pointer, specificGravity.c, voidRatio.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `soil::unit_weight_saturated_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null.
    public static func unitWeightSaturatedPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 2)
        try Support.expectCount("stdDevs", stdDevs.count, 2)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 2)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_unit_weight_saturated_propagate(DefaultSettings.shared.pointer, values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `soil::unit_weight_buoyant_u`: a value and a standard deviation for each input.
    public static func unitWeightBuoyantU(specificGravity: Measured, voidRatio: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_unit_weight_buoyant_u(DefaultSettings.shared.pointer, specificGravity.c, voidRatio.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `soil::unit_weight_buoyant_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null.
    public static func unitWeightBuoyantPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 2)
        try Support.expectCount("stdDevs", stdDevs.count, 2)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 2)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_unit_weight_buoyant_propagate(DefaultSettings.shared.pointer, values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }

    /// `_u` form of `cyclic_stress_ratio` with the default setting.
    public static func cyclicStressRatioU(aMaxOverG: Measured, sigmaV: Measured, sigmaVEff: Measured, rD: Measured) throws -> Uncertain {
        var rmOut = rm_geotech_uncertain()
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_cyclic_stress_ratio_u(aMaxOverG.c, sigmaV.c, sigmaVEff.c, rD.c, &rmOut, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Uncertain(rmOut)
    }

    /// `_propagate` form of `cyclic_stress_ratio`: 5 inputs, the first is `equivalent_stress_fraction`; `correlation` has 5x5 numbers or is null; `gradient` has 5 numbers or is null.
    public static func cyclicStressRatioPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> Propagated {
        try Support.expectCount("values", values.count, 4)
        try Support.expectCount("stdDevs", stdDevs.count, 4)
        let rmCorrelation = try Support.flatten(correlation, values.count)
        var rmOut = rm_geotech_uncertain()
        var rmGradient = [Double](repeating: 0, count: 4)
        var rmDetail = rm_geotech_detail()
        let rmStatus = rm_geotech_cyclic_stress_ratio_propagate(values, stdDevs, rmCorrelation, &rmOut, &rmGradient, &rmDetail)
        try Support.check(rmStatus, rmDetail)
        return Propagated(result: Uncertain(rmOut), gradient: rmGradient)
    }
}
