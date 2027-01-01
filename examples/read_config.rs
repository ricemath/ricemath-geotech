//! Read the file `ricemath.yml` with the standard library and apply its section `geotech`.

use ricemath_geotech::settings::Settings;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    use std::io::Write as _;
    let mut out = std::io::stdout().lock();
    let mut settings = Settings::DEFAULT;
    match std::fs::read_to_string("ricemath.yml") {
        Ok(text) => match settings.apply_yaml(&text) {
            Ok(n) => writeln!(out, "applied {n} lines")?,
            Err(e) => writeln!(out, "ricemath.yml: {e}")?,
        },
        Err(_) => writeln!(out, "no ricemath.yml: the defaults stay")?,
    }
    writeln!(
        out,
        "speed of light: {}",
        settings.constants.speed_of_light.value()
    )?;
    Ok(())
}
