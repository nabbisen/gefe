//! The marker of the fresh pass.
//!
//! The weekly run builds the tests with the flag `gefe_fresh_seeds`, under
//! which each property test takes a fresh seed. The test below exists only
//! under that flag. `gate.py test --fresh` fails when it did not run, so a
//! pass that silently used the fixed seeds is found.

#[cfg(gefe_fresh_seeds)]
#[test]
fn the_fresh_pass_ran() {}
