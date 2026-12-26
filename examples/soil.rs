//! Soil phase relations and shear strength with uncertainty: `cargo run --example soil`.

#![expect(
    clippy::print_stdout,
    clippy::unwrap_used,
    reason = "kept to keep the result bits and the C boundary as they are"
)]
use ricemath_geotech::settings::Settings;
use ricemath_geotech::soil::{
    mohr_coulomb_shear_strength, mohr_coulomb_shear_strength_u, unit_weight_saturated,
    unit_weight_saturated_u,
};
use ricemath_geotech::uncertain::Measured;

fn main() {
    // Plain calls first: Gs = 2.7, e = 0.6; c = 10 kPa, effective stress 100 kPa, phi = 30 degrees.
    let phi = 30.0_f64.to_radians();
    println!(
        "saturated unit weight: {:.1} N/m^3",
        unit_weight_saturated(2.7, 0.6).unwrap()
    );
    println!(
        "shear strength: {:.1} Pa",
        mohr_coulomb_shear_strength(10e3, 100e3, phi).unwrap()
    );
    // The same with a standard deviation for each input.
    let m = |v, sd| Measured::new(v, sd).unwrap();
    let w = unit_weight_saturated_u(&Settings::DEFAULT, m(2.7, 0.02), m(0.6, 0.05)).unwrap();
    println!("saturated unit weight: {w} N/m^3");
    let tau = mohr_coulomb_shear_strength_u(m(10e3, 2e3), m(100e3, 5e3), m(phi, 0.03)).unwrap();
    println!("shear strength: {tau} Pa");
}
