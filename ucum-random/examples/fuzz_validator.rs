//! Property-test a unit validator with random valid and invalid input.
//!
//! The "validator under test" here is a deliberately naive one, so the run
//! shows what such a test finds. Swap in your own.
//!
//! ```sh
//! cargo run -p ucum-random --example fuzz_validator
//! ```

use ucum_random::Generator;

/// A naive validator: accepts anything made of "unit-looking" characters.
fn naive_is_valid(expression: &str) -> bool {
    !expression.is_empty()
        && expression
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "[]{}()._/*^'%-+".contains(c))
}

fn main() -> Result<(), ucum_random::RandomError> {
    let mut fake = Generator::seeded(2026)?;
    let (mut false_rejects, mut false_accepts) = (Vec::new(), Vec::new());

    for _ in 0..2_000 {
        // Every generated expression is valid UCUM: the validator must accept it.
        let good = fake.expression();
        if !naive_is_valid(&good) {
            false_rejects.push(good);
        }
        // Every generated invalid expression is invalid: it must be rejected.
        let bad = fake.invalid_expression();
        if naive_is_valid(&bad) {
            false_accepts.push(bad);
        }
    }

    println!(
        "valid expressions wrongly rejected: {}",
        false_rejects.len()
    );
    for e in false_rejects.iter().take(5) {
        println!("  {e}");
    }
    println!(
        "invalid expressions wrongly accepted: {}",
        false_accepts.len()
    );
    for e in false_accepts.iter().take(5) {
        println!("  {e}");
    }
    Ok(())
}
