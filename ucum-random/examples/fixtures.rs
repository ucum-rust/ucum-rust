//! Write a CSV of fake lab results: patient, analyte, value, unit, and the
//! value converted to a reference unit.
//!
//! ```sh
//! cargo run -p ucum-random --example fixtures            # 20 rows, seed 1
//! cargo run -p ucum-random --example fixtures -- 100 7   # 100 rows, seed 7
//! ```

use ucum_random::{Config, Generator};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let rows: usize = args.next().map_or(Ok(20), |a| a.parse())?;
    let seed: u64 = args.next().map_or(Ok(1), |a| a.parse())?;

    // Everyday units, short expressions, and now and then a temperature.
    let config = Config::default()
        .with_common(true)
        .with_max_components(2)
        .with_max_depth(0)
        .with_annotation_probability(0.0)
        .with_special_probability(0.1);
    let mut fake = Generator::seeded(seed)?.with_config(config);

    println!("patient,from_value,from_unit,to_value,to_unit");
    for row in 0..rows {
        // A conversion is a value in one unit and the same quantity in another.
        let c = fake.conversion();
        println!(
            "P{:04},{},{},{},{}",
            row + 1,
            ucum_rust::format_number(c.value),
            csv(&c.from),
            ucum_rust::format_number(c.result),
            csv(&c.to)
        );
    }
    Ok(())
}

/// Quote a CSV field when it holds a comma or a double quote. UCUM codes
/// have neither today, but annotations may, so a fixture writer should not
/// assume.
fn csv(field: &str) -> String {
    if field.contains([',', '"']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}
