//! # hermes-invariant-audit
//!
//! Executable audits of the P56-60 verification checklist.
//!
//! The crate evaluates the checklist's closed forms and scans source for
//! the F-1..F-9 code smells named there. It does not endorse those
//! quantities, and it makes no claim about minds or consciousness.
//!
//! ```rust
//! use hermes_invariant_audit::{conservation_holds, kappa};
//!
//! assert!((kappa(0.5) - 1.0).abs() < 1e-12);
//! assert!((kappa(0.4) - (-0.5f64).exp()).abs() < 1e-12);
//! assert!(conservation_holds(0.50, 0.25, 0.25));
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod checks;
pub mod forms;
pub mod report;
pub mod scan;

pub use checks::{check_ids, coverage, design_ids, run_check, CheckOutcome, CheckResult};
pub use forms::{
    combine_expect, conservation_holds, delta_eq, delta_star, kappa, kappa_with_denom, molt_m, phi,
    sigma2, staleness, tau2_from_sigma2, tau_star,
};
pub use report::{render_json, render_markdown, ScanReport};
pub use scan::{scan_path, Finding};

/// Creative-zone kernel denominator, exactly as the checklist states.
pub const KAPPA_DENOM: f64 = 0.02;
/// CONS-1 float tolerance, exactly as the checklist states.
pub const CONS_EPS: f64 = 1e-4;
/// Closed-form f64 identity tolerance. Metric scaffolding, not exact substrate.
pub const TOL: f64 = 1e-12;
/// Checklist source digest.
pub const CHECKLIST_SHA256: &str =
    "69b368a833a1766e520e89d974d2ccd26475393ea0e67b95b6642bda4c195146";

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;
