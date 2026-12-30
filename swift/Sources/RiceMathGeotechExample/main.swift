import RiceMathGeotech

// A strip footing, 2 m wide, on sand: c = 0, q = 18000 Pa, gamma = 18000 N/m3, phi = 30 degrees.
let phi = 30.0 * Double.pi / 180.0
let b = try Geotech.terzaghiBearingCapacity(
    c: 0, q: 18000, gamma: 18000, b: 2, phi: phi, shape: Geotech.shapeContinuous, localShear: false)
print("q_ult = \(Int(b.qUlt.rounded())) Pa")

// The same call with uncertain numbers: the width is 2.0 m with a standard deviation of 0.1 m.
let u = try Geotech.terzaghiBearingCapacityU(
    c: Measured(0), q: Measured(18000), gamma: Measured(18000), b: Measured(2, stdDev: 0.1),
    phi: Measured(phi), shape: Geotech.shapeContinuous, localShear: false)
print("q_ult = \(Int(u.value.rounded())) Pa, standard deviation \(Int(u.stdDev.rounded())) Pa")

// An error: a porosity of 2 is not valid.
do {
    _ = try Geotech.voidRatioFromPorosity(porosity: 2.0)
} catch let error as GeotechError {
    print("error \(error.kind) in \(error.argument)")
}
