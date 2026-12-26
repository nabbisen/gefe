//! The benchmarks of gefe.
//!
//! Performance claims rest on benchmarks that are kept in the repository.
//! This package holds them, with one small harness. Nothing depends on it,
//! and it is not published.
//!
//! Each benchmark is a program under `src/bin/`, and `gate.py bench` builds
//! and runs every one of them.
//!
//! | Program | Workload |
//! |---|---|
//! | `rng` | The generator: 64-bit draws and bounded draws |
//! | `math` | `sqrt` and `ln` beside the functions of the platform |
//! | `engine` | The engine's own time for each individual and generation |

pub mod harness;
pub mod platform;
