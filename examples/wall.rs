//! A 4 m wall on sand: the Rankine active force with the uncertainty of the friction angle, and a check of a
//! gravity wall.
use ricemath_geotech::uncertain::Measured;
use ricemath_geotech::wall::{
    WallForce, rankine_ka, rankine_ka_u, rankine_lateral_force, retaining_wall_stability,
};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    use std::io::Write as _;
    let mut out = std::io::stdout().lock();
    let phi = 32.0_f64.to_radians();
    let ka = rankine_ka(phi, 0.0)?;
    let ka_u = rankine_ka_u(Measured::new(phi, 0.03)?, Measured::exact(0.0))?;
    writeln!(out, "Ka = {ka:.4}; with the uncertainty of phi: {ka_u}")?;
    let f = rankine_lateral_force(ka, 18.0e3, 4.0, 0.0, 0.0, true)?;
    writeln!(
        out,
        "force {:.0} N/m, acting {:.3} m above the base",
        f.force_kept,
        f.arm_kept.ok_or("no arm kept")?
    )?;
    let forces = [
        WallForce {
            vertical: 150.0e3,
            horizontal: 0.0,
            arm_x: 1.4,
            arm_y: 0.0,
        },
        WallForce {
            vertical: 0.0,
            horizontal: f.force_kept,
            arm_x: 0.0,
            arm_y: f.arm_kept.ok_or("no arm kept")?,
        },
    ];
    let r = retaining_wall_stability(&forces, 2.8, 0.5, 0.0, 0.0)?;
    writeln!(
        out,
        "overturning {:.2}, sliding {:.2}, e = {:.3} m, q max = {:.0} Pa",
        r.overturning, r.sliding, r.eccentricity, r.q_max
    )?;
    Ok(())
}
