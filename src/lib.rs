//! Termion is a pure Rust, bindless library for low-level handling, manipulating
//! and reading information about terminals.
//!
//! This is a vendored, cross-platform subset: all Unix/Linux-specific code
//! (raw mode, TTY introspection, async stdin, cursor-position detection) has
//! been removed.  Only the input-parsing and pure ANSI-formatting modules remain.
#![warn(missing_docs)]

extern crate numtoa;
#[cfg(feature = "serde")]
extern crate serde;

#[macro_use]
mod macros;
pub mod clear;
pub mod color;
pub mod event;
pub mod input;
pub mod scroll;
pub mod style;
