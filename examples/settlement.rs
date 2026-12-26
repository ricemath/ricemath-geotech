//! A 2 m square footing on clay: the stress increase under its centre, the primary consolidation settlement
//! with its uncertainty, and the time to 90 % consolidation.
#![expect(
    clippy::print_stdout,
    clippy::unwrap_used,
    reason = "kept to keep the result bits and the C boundary as they are"
)]
use ricemath_geotech::settlement::{
    consolidation_time_factor, primary_consolidation_settlement_u, rectangular_load_stress,
    time_factor_from_degree,
};
use ricemath_geotech::uncertain::Measured;

fn main() {
    // 150 kPa on a 2 m by 2 m footing; the layer is 4 m thick and its middle is 3 m below the footing.
    let d_sigma = rectangular_load_stress(150.0e3, 2.0, 2.0, 1.0, 1.0, 3.0).unwrap();
    println!("stress increase at 3 m: {d_sigma:.0} Pa");
    let s = primary_consolidation_settlement_u(
        Measured::exact(4.0),
        Measured::new(0.8, 0.05).unwrap(),
        Measured::new(0.3, 0.03).unwrap(),
        Measured::new(0.05, 0.01).unwrap(),
        Measured::exact(60.0e3),
        Measured::new(d_sigma, 0.1 * d_sigma).unwrap(),
        Measured::new(80.0e3, 8.0e3).unwrap(),
    )
    .unwrap();
    println!("primary settlement: {s} m");
    let tv = time_factor_from_degree(0.9).unwrap();
    // one-sided drainage, 4 m path, cv = 2e-7 m^2/s: t = T h^2/cv
    let t = tv * 16.0 / 2.0e-7;
    println!("T90 = {tv:.4}, t = {:.2} years", t / 3.156e7);
    println!(
        "check: {:.4}",
        consolidation_time_factor(2.0e-7, t, 4.0).unwrap()
    );
}
