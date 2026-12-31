//! One test per checklist check-ID. Boundary values are the ones the doc states.

use hermes_invariant_audit::checks::{check_ids, coverage, design_ids, run_all, run_check};
use hermes_invariant_audit::forms::*;
use hermes_invariant_audit::{conservation_holds, kappa, CheckOutcome, CONS_EPS, KAPPA_DENOM, TOL};

fn assert_design(id: &str) {
    let r = run_check(id);
    assert_eq!(r.outcome, CheckOutcome::Design, "{id}: {}", r.detail);
    assert!(r.detail.contains("[design]"), "{id} detail: {}", r.detail);
}

fn assert_pass(id: &str) {
    let r = run_check(id);
    assert_eq!(r.outcome, CheckOutcome::Pass, "{id}: {}", r.detail);
}

#[test]
fn census_is_67_with_53_implemented() {
    assert_eq!(check_ids().len(), 67);
    assert_eq!(design_ids().len(), 14);
    assert_eq!(coverage(), (53, 67));
    let all = run_all();
    assert_eq!(all.len(), 67);
    let design = all
        .iter()
        .filter(|r| r.outcome == CheckOutcome::Design)
        .count();
    let pass = all
        .iter()
        .filter(|r| r.outcome == CheckOutcome::Pass)
        .count();
    let fail = all
        .iter()
        .filter(|r| r.outcome == CheckOutcome::Fail)
        .count();
    assert_eq!(design, 14);
    assert_eq!(fail, 0);
    assert_eq!(pass, 53);
}

#[test]
fn cons_1() {
    assert!(conservation_holds(0.50, 0.30, 0.20));
    assert!(!conservation_holds(0.50, 0.30, 0.21));
    assert!(!conservation_holds(-0.1, 0.6, 0.5));
    assert!((CONS_EPS - 1e-4).abs() == 0.0);
    assert_pass("CONS-1");
}

#[test]
fn cons_2() {
    assert!(conservation_bounds(0.5, 0.25, 0.25));
    assert!(!conservation_bounds(0.5, 0.2, 0.26));
    assert_pass("CONS-2");
}

#[test]
fn cons_3() {
    assert!((eta_quadratic(0.5) - 0.25).abs() <= TOL);
    assert!((eta_linear(1.0, 0.5) - 0.5).abs() <= TOL);
    assert_pass("CONS-3");
}

#[test]
fn cons_4() {
    assert_design("CONS-4");
}

#[test]
fn cons_5() {
    assert_design("CONS-5");
}

#[test]
fn ck_1() {
    assert!((KAPPA_DENOM - 0.02).abs() == 0.0);
    assert!((kappa(0.5) - kappa_with_denom(0.5, 0.02)).abs() <= TOL);
    assert_pass("CK-1");
}

#[test]
fn ck_2() {
    assert!((kappa(0.5) - 1.0).abs() <= TOL);
    assert_pass("CK-2");
}

#[test]
fn ck_3() {
    let e = (-0.5f64).exp();
    assert!((kappa(0.4) - e).abs() <= TOL);
    assert!((kappa(0.6) - e).abs() <= TOL);
    assert_pass("CK-3");
}

#[test]
fn ck_4() {
    let ratio = kappa(0.5) / kappa(0.4);
    assert!(ratio >= 1.13);
    assert!((ratio - (0.5f64).exp()).abs() <= TOL);
    assert_pass("CK-4");
}

#[test]
fn ck_5() {
    assert!(zone_interiors_disjoint());
    assert!(union_is_not_one_zone());
    assert!(in_waking_zone(0.5) && !in_oneiric_zone(0.5));
    assert_pass("CK-5");
}

#[test]
fn tm_1() {
    assert!((phi(0.0, 1.0) - 1.0).abs() <= TOL);
    assert!(phi(1.0, 1.0) < phi(0.0, 1.0));
    assert!(phi(2.0, 1.0) < phi(1.0, 1.0));
    assert_pass("TM-1");
}

#[test]
fn tm_2() {
    assert!(phi(100.0, 1.0) < phi(0.0, 1.0));
    assert!(phi(1.0e6, 1.0) < 1e-4);
    assert_pass("TM-2");
}

#[test]
fn tm_3() {
    let r0 = crystallization_rate(1.0, 0.5, 0.5, 0.0, 1.0);
    let r1 = crystallization_rate(1.0, 0.5, 0.5, 1.0, 1.0);
    let r2 = crystallization_rate(1.0, 0.5, 0.5, 2.0, 1.0);
    assert!(r1 < r0 && r2 < r1);
    assert_pass("TM-3");
}

#[test]
fn tm_4() {
    assert_design("TM-4");
}

#[test]
fn tm_5() {
    assert!((t_idle(1.0, 0.5, 0.0, 1.0) - 1.0).abs() <= TOL);
    assert!(t_idle(1.0, 0.5, 1.0, 1.0) > 1.0);
    assert_pass("TM-5");
}

#[test]
fn mlt_1() {
    assert!((tv_distance(&[0.5, 0.5], &[0.5, 0.5]) - 0.0).abs() <= TOL);
    assert!((tv_distance(&[1.0, 0.0], &[0.0, 1.0]) - 1.0).abs() <= TOL);
    assert_pass("MLT-1");
}

#[test]
fn mlt_2() {
    assert!((staleness(5.0, 1.0, 0.0) - 0.0).abs() <= TOL);
    assert!((staleness(5.0, 1.0, 1.0) - 4.0).abs() <= TOL);
    assert_pass("MLT-2");
}

#[test]
fn mlt_3() {
    let a = melt_pressure(0.01, 0.2, 2.0, 0.0, 0.5).abs();
    let b = melt_pressure(0.01, 0.2, 3.0, 0.0, 0.5).abs();
    assert!(b > a);
    assert_pass("MLT-3");
}

#[test]
fn mlt_4() {
    let low = melt_pressure(0.01, 0.2, 3.0, 0.0, 0.2).abs();
    let high = melt_pressure(0.01, 0.2, 3.0, 0.0, 0.9).abs();
    assert!(high > low);
    assert_pass("MLT-4");
}

#[test]
fn mlt_5() {
    let cryst = crystallization_rate(1.0, 0.5, 0.5, 1.0, 1.0);
    let early = composite_rate(cryst, melt_rate(0.5, 0.5, 0.1, 0.0, 0.5));
    let late = composite_rate(cryst, melt_rate(0.5, 0.5, 10.0, 0.0, 0.5));
    assert!(early > 0.0 && late < 0.0);
    assert_pass("MLT-5");
}

#[test]
fn adv_1() {
    let d = delta_from_gamma_eta(0.5, 0.25);
    assert!((d - 0.25).abs() <= TOL);
    assert!(d > 0.0);
    assert_pass("ADV-1");
}

#[test]
fn adv_2() {
    let t0 = t_recovery(1.0, 1.0, 0.0, 0.01);
    assert!(t0.is_finite());
    assert_pass("ADV-2");
}

#[test]
fn adv_3() {
    let t_small = t_recovery(1.0, 1.0, 0.05, 0.01);
    let t_large = t_recovery(1.0, 1.0, 0.10, 0.01);
    assert!(t_small > t_large);
    assert_pass("ADV-3");
}

#[test]
fn adv_4() {
    assert!((delta_spike_proxy(0.5) - 0.01).abs() <= TOL);
    assert!(delta_spike_proxy(0.3) > delta_spike_proxy(0.5));
    assert_pass("ADV-4");
}

#[test]
fn adv_5() {
    assert_design("ADV-5");
}

#[test]
fn molt_1() {
    let cap = crystallization_rate(1.0, 0.5, 0.5, 1.0, 1.0);
    assert!(molt_triggered(cap + 0.01, cap));
    assert!(!molt_triggered(cap - 0.01, cap));
    assert_pass("MOLT-1");
}

#[test]
fn molt_2() {
    let tau_l = 1.0 / 1.0f64.sqrt();
    let tau_4l = 1.0 / 4.0f64.sqrt();
    assert!((tau_4l / tau_l - 0.5).abs() <= TOL);
    assert_pass("MOLT-2");
}

#[test]
fn molt_3() {
    let m0 = molt_m(0.0, 1.0);
    let md = molt_m(0.2, 1.0);
    let minf = molt_m(20.0, 1.0);
    assert!(m0.is_finite() && md.is_finite());
    assert!((minf - 1.0).abs() < 1e-6);
    assert_pass("MOLT-3");
}

#[test]
fn molt_4() {
    let mut prev = molt_m(0.2, 1.0);
    let mut t = 0.2;
    while t < 5.0 {
        t += 0.01;
        let cur = molt_m(t, 1.0);
        assert!(cur + 1e-15 >= prev);
        prev = cur;
    }
    assert_pass("MOLT-4");
}

#[test]
fn molt_5() {
    assert_design("MOLT-5");
}

#[test]
fn molt_6() {
    assert_design("MOLT-6");
}

#[test]
fn drm_1() {
    let a = t_idle(1.0, 0.4, 0.0, 2.0);
    let b = t_idle(1.0, 0.4, 2.0, 2.0);
    let c = t_idle(1.0, 0.4, 20.0, 2.0);
    assert!(b > a && c > b && c < 1.4 + 1e-12);
    assert_pass("DRM-1");
}

#[test]
fn drm_2() {
    assert!(delta_drift(0.5, 0.8) < 0.0);
    assert!(delta_drift(0.5, 0.2) > 0.0);
    assert_pass("DRM-2");
}

#[test]
fn drm_3() {
    assert_design("DRM-3");
}

#[test]
fn drm_4() {
    assert_design("DRM-4");
}

#[test]
fn drm_5() {
    let d = delta_eq(1.0, 2.0, 0.5);
    assert!((d - 2.0 / 3.0).abs() <= TOL);
    assert!((0.6..=0.8).contains(&d));
    assert_pass("DRM-5");
}

#[test]
fn drm_6() {
    assert!(in_waking_zone(0.6) && in_oneiric_zone(0.6));
    assert!(zone_interiors_disjoint());
    assert_pass("DRM-6");
}

#[test]
fn drm_7() {
    assert!((f_star(0.2, 0.2) - 0.5).abs() <= TOL);
    assert!((f_star(0.25, 0.75) - 0.25).abs() <= TOL);
    assert_pass("DRM-7");
}

#[test]
fn drm_8() {
    assert!((f_star(0.0, 0.4) - 0.0).abs() <= TOL);
    assert_pass("DRM-8");
}

#[test]
fn drm_9() {
    assert_design("DRM-9");
}

#[test]
fn drm_10() {
    assert_design("DRM-10");
}

#[test]
fn ua_1() {
    let p = [0.7, 0.3];
    let z = [0.0, 0.0];
    let ph = [0.0, 0.0];
    let id = combine_belief(&p, &ph, &z, &ph, 0.5);
    assert!((id[0] - 0.7).abs() <= TOL && (id[1] - 0.3).abs() <= TOL);
    let a = combine_belief(&p, &ph, &[0.6, 0.4], &[0.1, -0.1], 0.5);
    let b = combine_belief(&[0.6, 0.4], &[0.1, -0.1], &p, &ph, 0.5);
    assert!((a[0] - b[0]).abs() <= TOL && (a[1] - b[1]).abs() <= TOL);
    assert_pass("UA-1");
}

#[test]
fn ua_2() {
    assert!(sigma2(0.0).is_infinite());
    assert!((sigma2(1.0) - 0.0).abs() <= TOL);
    assert_pass("UA-2");
}

#[test]
fn ua_3() {
    let v = combine_expect(0.25, 0.25, 0.5, 0.0);
    let expect = 0.25 + 0.25 + 2.0 * 0.25 * 0.25 * 1.0;
    assert!((v - expect).abs() <= TOL);
    assert_pass("UA-3");
}

#[test]
fn ua_4() {
    assert!((combine_expect(0.25, 0.25, 0.0, 0.0) - 0.5).abs() <= TOL);
    assert!((combine_expect(0.25, 0.25, 0.0, 1.2) - 0.5).abs() <= TOL);
    assert_pass("UA-4");
}

#[test]
fn ua_5() {
    let v = combine_expect(0.25, 0.25, 1.0, 0.0);
    assert!((v - (0.25 + 0.25 + 2.0 * 0.25)).abs() <= TOL);
    assert_pass("UA-5");
}

#[test]
fn ua_6() {
    let mut prev = combine_expect(0.25, 0.25, 0.0, 0.0);
    for i in 1..=10 {
        let tau = i as f64 / 10.0;
        let cur = combine_expect(0.25, 0.25, tau, 0.0);
        assert!((cur - prev).abs() <= 0.2);
        prev = cur;
    }
    assert_pass("UA-6");
}

#[test]
fn ua_7() {
    assert_design("UA-7");
}

#[test]
fn ua_8() {
    assert!((t_star(0.0, 1.0, 1.0) - 1.0).abs() <= TOL);
    assert_pass("UA-8");
}

#[test]
fn ua_9() {
    let s = sigma2(0.5);
    let tau2 = tau2_from_sigma2(s);
    let wrong = (-s / 2.0).exp();
    assert!((tau2 - 0.25).abs() <= TOL);
    assert!((tau2 - wrong).abs() > 1e-6);
    assert_pass("UA-9");
}

#[test]
fn ua_10() {
    assert_eq!(tau_zone(0.2), Some("RED"));
    assert_eq!(tau_zone(0.5), Some("YELLOW"));
    assert_eq!(tau_zone(0.8), Some("GREEN"));
    assert_eq!(tau_zone(0.3), None);
    assert_eq!(tau_zone(0.7), None);
    assert_pass("UA-10");
}

#[test]
fn opt_1() {
    let s = (1.0 + 0.01f64).sqrt();
    let expect = (s - 0.1) / (1.0 + s);
    assert!((delta_star(1.0, 1.0, 0.1) - expect).abs() <= TOL);
    assert_pass("OPT-1");
}

#[test]
fn opt_2() {
    assert!((delta_star(0.0, 1.0, 0.1) - 0.0).abs() <= TOL);
    assert!(delta_star(1.0e12, 1.0, 0.1) <= 1.0);
    assert_pass("OPT-2");
}

#[test]
fn opt_3() {
    assert!((tau_star(0.0, 1.0) - 0.0).abs() <= TOL);
    assert!((tau_star(1.0, 1.0) - 0.5).abs() <= TOL);
    assert!(tau_star(1.0e12, 1.0) > 0.999);
    assert_pass("OPT-3");
}

#[test]
fn opt_4() {
    let coupled = delta_star_coupled(0.5, 0.1);
    assert!((coupled - (0.5 * 0.1 + 0.5 * 0.25)).abs() <= TOL);
    assert_pass("OPT-4");
}

#[test]
fn opt_5() {
    assert_design("OPT-5");
}

#[test]
fn ct_1() {
    let m = molt_m(0.3, 1.0);
    assert!(m > 0.0 && m < 1.0);
    assert_pass("CT-1");
}

#[test]
fn ct_2() {
    let m0 = molt_m(0.0, 1.0);
    assert!(m0 > 0.0 && m0 < 1.0);
    assert_pass("CT-2");
}

#[test]
fn ct_3() {
    let md = molt_m(0.2, 1.0);
    assert!(md < molt_m(0.1, 1.0) && md < molt_m(0.3, 1.0));
    assert_pass("CT-3");
}

#[test]
fn ct_4() {
    assert!(is_ctf(0.2, 0.5, "GREEN"));
    assert!(!is_ctf(0.2, 0.5, "RED"));
    assert!(!is_ctf(0.8, 0.5, "GREEN"));
    assert_pass("CT-4");
}

#[test]
fn ct_5() {
    assert!((alpha_molt(1.0, 0.0, 1.0) - 1.0).abs() <= TOL);
    assert!((alpha_molt(1.0, 1.0, 1.0) - 0.0).abs() <= TOL);
    assert_pass("CT-5");
}

#[test]
fn ct_6() {
    assert!(stagger_ok(&[0.0, 0.5, 1.0], 1.0));
    assert!(!stagger_ok(&[0.0, 0.4], 1.0));
    assert_pass("CT-6");
}

#[test]
fn ct_7() {
    assert!(vulnerable_count_ok(&[0.4, 0.8, 0.9]));
    assert!(!vulnerable_count_ok(&[0.4, 0.3, 0.9]));
    assert_pass("CT-7");
}

#[test]
fn ct_8() {
    assert_design("CT-8");
}

#[test]
fn ct_9() {
    assert_design("CT-9");
}

#[test]
fn ct_10() {
    let d = delta_at_molt(0.2, 0.85, 0.0225);
    assert!((d - 0.83).abs() < 0.01);
    assert_pass("CT-10");
}

#[test]
fn ct_11() {
    let w_molt = omega(1.0);
    let w_env = omega(2.0);
    assert!((w_molt - w_env).abs() > 1e-9);
    assert_pass("CT-11");
}
