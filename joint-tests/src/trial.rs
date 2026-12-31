//! Trials of the design of the drivers, made before anything is built on it
//! (RFC 002, unit 002/01, "The check first").
//!
//! **No code of gefe.** Each module tries one part of what the RFC says a
//! driver does with threads, and its tests show what the three platforms
//! make of it. What a later unit builds in `gefe` is written there anew, from
//! the RFC.
//!
//! | Module | The point of the design that it tries |
//! |---|---|
//! | `spawn` | Threads started through the builder of the standard library with a stack of a stated size, a request that the system refuses, and the thread of the stated answers |
//! | `batch` | A batch on several threads: the driver's flag, a panic that is passed on, the check of the floating-point environment in a worker, the two arrangements of the second evaluations, and results placed by index |

pub(crate) mod batch;
pub(crate) mod spawn;
