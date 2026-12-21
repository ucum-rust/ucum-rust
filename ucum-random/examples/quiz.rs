//! Print a short unit-conversion quiz with an answer key.
//!
//! ```sh
//! cargo run -p ucum-random --example quiz            # a different quiz each run
//! cargo run -p ucum-random --example quiz -- 42      # a fixed quiz
//! ```

use ucum_random::{Config, Generator, Rng};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let rng = match std::env::args().nth(1) {
        Some(seed) => Rng::new(seed.parse()?),
        None => Rng::from_entropy(),
    };
    let ucum = ucum_rust::ucum()?;
    let config = Config::default()
        .with_common(true)
        .with_special_probability(0.2);
    let mut fake = Generator::new(ucum, rng)?.with_config(config);

    let questions: Vec<_> = std::iter::repeat_with(|| fake.conversion())
        .take(5)
        .collect();
    for (i, q) in questions.iter().enumerate() {
        println!(
            "{}. Convert {} {} to {}, that is {}.",
            i + 1,
            ucum_rust::format_number(q.value),
            q.from,
            q.to,
            ucum.display_name(&q.to)?
        );
    }
    println!("\nAnswers:");
    for (i, q) in questions.iter().enumerate() {
        println!("{}. {q}", i + 1);
    }
    Ok(())
}
