//! A strip footing on sand by the three methods, with the uncertainty of the Meyerhof result.
#![expect(
    clippy::print_stdout,
    clippy::unwrap_used,
    reason = "kept to keep the result bits and the C boundary as they are"
)]
#![expect(
    clippy::many_single_char_names,
    reason = "kept from the earlier code: the lint fires and the result does not change"
)]
use ricemath_geotech::bearing::{
    TerzaghiShape, hansen_bearing_capacity, meyerhof_bearing_capacity, meyerhof_bearing_capacity_u,
    terzaghi_bearing_capacity,
};
use ricemath_geotech::uncertain::Measured;

fn main() {
    let phi = 32.0_f64.to_radians();
    let (q, gamma, b) = (18.0e3, 18.0e3, 2.0);
    let t =
        terzaghi_bearing_capacity(0.0, q, gamma, b, phi, TerzaghiShape::Continuous, false).unwrap();
    let m = meyerhof_bearing_capacity(0.0, q, gamma, b, f64::INFINITY, 1.0, phi, 0.0).unwrap();
    let h = hansen_bearing_capacity(
        0.0,
        q,
        gamma,
        b,
        f64::INFINITY,
        1.0,
        phi,
        1.0,
        0.0,
        0.0,
        0.0,
        0.0,
    )
    .unwrap();
    println!(
        "Terzaghi {:.0} Pa, Meyerhof {:.0} Pa, Hansen {:.0} Pa",
        t.q_ult, m.q_ult, h.q_ult
    );
    let x = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let u = meyerhof_bearing_capacity_u(
        x(0.0, 0.0),
        x(q, 1.0e3),
        x(gamma, 0.5e3),
        x(b, 0.02),
        Measured::exact(f64::INFINITY),
        x(1.0, 0.05),
        x(phi, 0.5_f64.to_radians()),
        x(0.0, 0.0),
    )
    .unwrap();
    println!("Meyerhof {u}");
}
