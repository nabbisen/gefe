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
//! | `walk` | The walk of the sample, where the driver makes it |
//! | `thread_start` | Starting and joining the threads of a batch |
//! | `report` | The pass that builds a report, for criterion 14 of M2 |

pub mod harness;
pub mod platform;
