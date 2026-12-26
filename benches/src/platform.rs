//! The math functions of the platform, which gefe's own are compared with.
//!
//! gefe never calls them: they differ between platforms. This module is the
//! one that does, for the benchmarks alone.

#[cfg(test)]
mod tests;

/// The square root of the platform.
#[expect(
    clippy::disallowed_methods,
    reason = "the one module of the benchmarks that calls the platform's math functions, for comparison (RFC 001, \"The workspace\")"
)]
#[must_use]
pub fn sqrt(x: f64) -> f64 {
    x.sqrt()
}

/// The natural logarithm of the platform.
#[expect(
    clippy::disallowed_methods,
    reason = "the one module of the benchmarks that calls the platform's math functions, for comparison (RFC 001, \"The workspace\")"
)]
#[must_use]
pub fn ln(x: f64) -> f64 {
    x.ln()
}
