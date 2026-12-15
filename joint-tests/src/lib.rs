//! Joint tests of gefe.
//!
//! `gefe-engine` and `gefe-ga` may not depend on each other, also not for
//! tests (ADR-0002). What needs both lives here. Nothing depends on this
//! package, and it is not published.

#[cfg(test)]
mod fresh_pass;
