//! Criterion benchmarks for the public API. Run with `make test-benchmarks`.

use criterion::Criterion;
use std::hint::black_box;
use ucum_core::{Error, Ucum, ucum};

const EXPRESSIONS: &[&str] = &[
    "mg/dL",
    "kg.m/s2",
    "mmol/L",
    "4.[pi].10*-7.N/A2",
    "[in_i]",
    "m3.kg-1.s-2",
];

/// Check each workload once outside the timed loop so an invalid fixture
/// fails the run instead of silently measuring the error path.
fn measure<T, E>(
    c: &mut Criterion,
    name: &str,
    mut run: impl FnMut() -> Result<T, E>,
) -> Result<(), E> {
    run()?;
    c.bench_function(name, |b| b.iter(&mut run));
    Ok(())
}

fn main() -> Result<(), Error> {
    let mut c = Criterion::default().configure_from_args();
    measure(&mut c, "load essence table", Ucum::new)?;

    let u = ucum()?;
    measure(&mut c, "validate", || {
        EXPRESSIONS
            .iter()
            .try_for_each(|e| u.validate(black_box(e)))
    })?;
    measure(&mut c, "canonical", || {
        EXPRESSIONS.iter().try_for_each(|e| {
            black_box(u.canonical(black_box(e))?);
            Ok::<_, Error>(())
        })
    })?;
    measure(&mut c, "convert [in_i] to cm", || {
        u.convert(black_box(1.0), black_box("[in_i]"), black_box("cm"))
    })?;
    measure(&mut c, "convert [degF] to Cel", || {
        u.convert(black_box(98.6), black_box("[degF]"), black_box("Cel"))
    })?;
    let inches = u.converter("[in_i]", "cm")?;
    measure(&mut c, "converter [in_i] to cm", || {
        inches.convert(black_box(1.0))
    })?;
    let fahrenheit = u.converter("[degF]", "Cel")?;
    measure(&mut c, "converter [degF] to Cel", || {
        fahrenheit.convert(black_box(98.6))
    })?;
    measure(&mut c, "is_commensurable", || {
        u.is_commensurable(black_box("mmol/L"), black_box("umol/mL"))
    })?;
    measure(&mut c, "display_name", || {
        u.display_name(black_box("m3.kg-1.s-2"))
    })?;
    c.final_summary();
    Ok(())
}
