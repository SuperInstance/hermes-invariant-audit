//! Pre-registered kill battery. Thresholds are not moved after the first run.

use hermes_invariant_audit::forms::kappa_with_denom;
use hermes_invariant_audit::scan::scan_path;
use hermes_invariant_audit::{conservation_holds, kappa, KAPPA_DENOM, TOL};
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn modes_on(rel: &str) -> (Vec<&'static str>, usize) {
    let (findings, n) = scan_path(&root().join(rel)).expect("scan fixture");
    let mut modes: Vec<&'static str> = findings.iter().map(|f| f.mode).collect();
    modes.sort();
    modes.dedup();
    (modes, n)
}

#[test]
fn k_scan_f1_through_f9_fire() {
    let cases = [
        ("fixtures/fail/f1.rs", "F-1"),
        ("fixtures/fail/f2.rs", "F-2"),
        ("fixtures/fail/f3.rs", "F-3"),
        ("fixtures/fail/f4.rs", "F-4"),
        ("fixtures/fail/f5.rs", "F-5"),
        ("fixtures/fail/f6.rs", "F-6"),
        ("fixtures/fail/f7.rs", "F-7"),
        ("fixtures/fail/f8.rs", "F-8"),
        ("fixtures/fail/f9.rs", "F-9"),
    ];
    let mut fired = 0usize;
    for (path, mode) in cases {
        let (modes, n) = modes_on(path);
        assert_eq!(n, 1, "{path} files-scanned");
        assert!(
            modes.contains(&mode),
            "{mode} must fire on {path}; fired {modes:?}"
        );
        fired += 1;
    }
    assert_eq!(fired, 9);
}

#[test]
fn k_scan_clean_holds() {
    let (modes, n) = modes_on("fixtures/clean");
    assert_eq!(n, 1);
    assert!(modes.is_empty(), "clean fixture fired {modes:?}");
}

#[test]
fn k_kappa_width_wrong_denom_does_not_pass() {
    let mutated = kappa_with_denom(0.4, 0.1);
    let expected = (-0.5f64).exp();
    assert!((KAPPA_DENOM - 0.02).abs() == 0.0);
    assert!((kappa(0.4) - expected).abs() <= TOL);
    assert!(
        (mutated - expected).abs() > TOL,
        "wrong kappa width 0.1 must not match CK-3"
    );
    assert!((kappa_with_denom(0.5, 0.1) - 1.0).abs() <= TOL);
    assert!((mutated - kappa(0.4)).abs() > 1e-6);
}

#[test]
fn k_cons_eps_rejects_sum_miss() {
    assert!(conservation_holds(0.50, 0.30, 0.20));
    assert!(!conservation_holds(0.50, 0.30, 0.2002));
    assert!(!conservation_holds(0.50, 0.30, 0.21));
}

#[test]
fn preregistration_hash_file_is_frozen() {
    let text = std::fs::read_to_string(root().join("PRE-REGISTRATION.sha256")).unwrap();
    assert!(
        text.starts_with("536eb182138e5eb541e15f45eb394a0a5ee0a3731f95c3d5fff6e3814ce84fd4"),
        "{text}"
    );
    let body = std::fs::read_to_string(root().join("PRE-REGISTRATION.md")).unwrap();
    assert!(body.contains("K-KAPPA-WIDTH"));
    assert!(body.contains("Never re-tune after the first run."));
}
