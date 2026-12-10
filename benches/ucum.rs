//! Criterion benchmarks for the public API: `make test-benchmarks`.
//!
//! Errors are counted rather than unwrapped, so the benchmarks follow the
//! crate's no-panic lints (spec/01 rule 4).

use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use ucum_rust::{Ucum, ucum};

const EXPRESSIONS: &[&str] = &[
    "mg/dL",
    "kg.m/s2",
    "mmol/L",
    "4.[pi].10*-7.N/A2",
    "[in_i]",
    "m3.kg-1.s-2",
];

fn bench_load(c: &mut Criterion) {
    c.bench_function("load essence table", |b| {
        b.iter(|| Ucum::new().is_ok());
    });
}

fn bench_api(c: &mut Criterion) {
    let Ok(u) = ucum() else {
        return;
    };
    c.bench_function("validate", |b| {
        b.iter(|| {
            EXPRESSIONS
                .iter()
                .filter(|e| u.validate(black_box(e)).is_ok())
                .count()
        });
    });
    c.bench_function("canonical", |b| {
        b.iter(|| {
            EXPRESSIONS
                .iter()
                .filter(|e| u.canonical(black_box(e)).is_ok())
                .count()
        });
    });
    c.bench_function("convert [in_i] to cm", |b| {
        b.iter(|| u.convert(black_box(1.0), black_box("[in_i]"), black_box("cm")));
    });
    c.bench_function("convert [degF] to Cel", |b| {
        b.iter(|| u.convert(black_box(98.6), black_box("[degF]"), black_box("Cel")));
    });
    c.bench_function("is_commensurable", |b| {
        b.iter(|| u.is_commensurable(black_box("mmol/L"), black_box("umol/mL")));
    });
    c.bench_function("display_name", |b| {
        b.iter(|| u.display_name(black_box("m3.kg-1.s-2")));
    });
}

criterion_group!(benches, bench_load, bench_api);
criterion_main!(benches);
