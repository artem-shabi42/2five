//! Lightweight logging macros shared by all workspace crates.
//!
//! `debug!` is compiled as a no-op in release builds. The other macros always
//! write to standard error.

mod macros;
