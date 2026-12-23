//! kikizake: conformance tests for the Windows graphics APIs (README.md, SPEC.md).
//!
//! A case file (cases/<suite>.txt) is a list of cases, each a short program of API calls in a
//! line language. The executor (runner/) runs it on a real system and prints what the
//! calls did; Windows' output is the reference (golden). The models here are executable
//! specifications of the same calls, written from Microsoft's documentation and corrected only
//! by Windows' recorded answers: they print what Windows should print. So
//!   * the model is checked against Windows (every recorded case),
//!   * any implementation (sake, Wine, ...) is checked against Windows' recorded answers, and
//!     against the model for as many fresh generated cases as wanted, with no Windows at hand.

// (Kani 0.68's compiler, a nightly of 2026-08-20, has as unstable what Rust 1.100 made stable:
// each such API the crate uses is turned on for it here, kikizake-lint kani-gates)
#![cfg_attr(kani, feature(vec_from_fn, trim_prefix_suffix))]

pub mod calls;
pub mod case;
pub mod compare;
pub mod dxbc;
pub mod shaders;
pub mod generators;
mod image_format;
mod ordered_parallel;
pub mod json;
pub mod learn;
pub mod lean;
mod proofs;
#[cfg(any(test, kani))]
mod d3d_proofs;
pub mod model;
pub mod resource_desc;
pub mod rng;
pub mod spec;
pub mod tla;
pub mod trace;
pub mod ttf;
pub mod ucd;
