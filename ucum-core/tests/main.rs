//! Integration tests: one binary, one module per suite.

#![expect(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    reason = "test helpers, like tests, may fail by panicking"
)]

mod api;
mod functional;
