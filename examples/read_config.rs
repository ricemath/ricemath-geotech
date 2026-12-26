//! Read the file `ricemath.yml` with the standard library and apply its section `geotech`.

#![expect(
    clippy::print_stdout,
    reason = "kept to keep the result bits and the C boundary as they are"
)]
use ricemath_geotech::settings::Settings;

fn main() {
    let mut settings = Settings::DEFAULT;
    match std::fs::read_to_string("ricemath.yml") {
        Ok(text) => match settings.apply_yaml(&text) {
            Ok(n) => println!("applied {n} lines"),
            Err(e) => println!("ricemath.yml: {e}"),
        },
        Err(_) => println!("no ricemath.yml: the defaults stay"),
    }
    println!(
        "speed of light: {}",
        settings.constants.speed_of_light.value()
    );
}
