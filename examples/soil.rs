//! Soil phase relations and shear strength with uncertainty: `cargo run --example soil`.

use ricemath_geotech::settings::Settings;
use ricemath_geotech::soil::{
    mohr_coulomb_shear_strength, mohr_coulomb_shear_strength_u, unit_weight_saturated,
    unit_weight_saturated_u,
};
use ricemath_geotech::uncertain::Measured;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    use std::io::Write as _;
    let mut out = std::io::stdout().lock();
    // Plain calls first: Gs = 2.7, e = 0.6; c = 10 kPa, effective stress 100 kPa, phi = 30 degrees.
    let phi = 30.0_f64.to_radians();
    writeln!(
        out,
        "saturated unit weight: {:.1} N/m^3",
        unit_weight_saturated(2.7, 0.6)?
    )?;
    writeln!(
        out,
        "shear strength: {:.1} Pa",
        mohr_coulomb_shear_strength(10e3, 100e3, phi)?
    )?;
    // The same with a standard deviation for each input.
    let m = |v, sd| Measured::new(v, sd);
    let w = unit_weight_saturated_u(&Settings::DEFAULT, m(2.7, 0.02)?, m(0.6, 0.05)?)?;
    writeln!(out, "saturated unit weight: {w} N/m^3")?;
    let tau = mohr_coulomb_shear_strength_u(m(10e3, 2e3)?, m(100e3, 5e3)?, m(phi, 0.03)?)?;
    writeln!(out, "shear strength: {tau} Pa")?;
    Ok(())
}
