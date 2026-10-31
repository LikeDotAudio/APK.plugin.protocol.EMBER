// Part of the APK.audio project — http://APK.audio — made by Anthony Kuzub
// MIT Licence. Free, for everyone, for ever. Full text in LICENSE at the root.
//! `apkaudio-ember` — a BER (X.690) TLV walker for Ember+ (Lawo).
//!
//! **DORMANT (2026-10-30):** no crate or process depends on it. It is kept
//! because it is the obvious shared BER reader (PLUGIN.TRENDNET's `read_tlv`
//! and the `PROTOCOL.DEV.EMBER` probe each roll their own) and it is small,
//! tested and honest about its limits; it gets a Glow node model with its
//! first consumer. If none adopts it, retire it the way LIB.NCP was retired
//! (pointer README, last-source commit named).
//!
//! * [`tree`] — plain Rust: [`tree::read_tlv`] → [`tree::BerTlv`] /
//!   [`tree::BerValue`]; `nom` stays behind it.
//! * `py` — the PyO3 adapter `EmberParser` / `#[pymodule] oaembertree_rs`,
//!   only with the `python` feature, which nothing enables.

// ONE lint is allowed, only with `python`, and it is not this crate's code:
// `unsafe_op_in_unsafe_fn` fires inside pyo3's `#[pymethods]` expansion.
#![cfg_attr(feature = "python", allow(unsafe_op_in_unsafe_fn))]

pub mod tree;

#[cfg(feature = "python")]
mod py;

/// This crate's own self test — what it can prove about itself with nothing
/// plugged in. Run by `cargo test`; see `apkaudio_contracts::self_test` for
/// the report shape. PLAN-459.01.
pub mod self_test;
