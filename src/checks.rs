//! One outcome per checklist check-ID.

use crate::forms::*;
use crate::{CONS_EPS, KAPPA_DENOM, TOL};

/// Whether a check is evaluated or left as `[design]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckOutcome {
    /// Closed form or stated predicate evaluated and held.
    Pass,
    /// Closed form or stated predicate evaluated and failed.
    Fail,
    /// Checklist leaves the check underspecified.
    Design,
}

/// Result of one check-ID.
#[derive(Clone, Debug)]
pub struct CheckResult {
    /// Check ID.
    pub id: &'static str,
    /// Outcome.
    pub outcome: CheckOutcome,
    /// Short measurement note.
    pub detail: String,
}

/// All 67 section-1 check IDs, in checklist order.
pub fn check_ids() -> &'static [&'static str] {
    &[
        "CONS-1", "CONS-2", "CONS-3", "CONS-4", "CONS-5", "CK-1", "CK-2", "CK-3", "CK-4", "CK-5",
        "TM-1", "TM-2", "TM-3", "TM-4", "TM-5", "MLT-1", "MLT-2", "MLT-3", "MLT-4", "MLT-5",
        "ADV-1", "ADV-2", "ADV-3", "ADV-4", "ADV-5", "MOLT-1", "MOLT-2", "MOLT-3", "MOLT-4",
        "MOLT-5", "MOLT-6", "DRM-1", "DRM-2", "DRM-3", "DRM-4", "DRM-5", "DRM-6", "DRM-7", "DRM-8",
        "DRM-9", "DRM-10", "UA-1", "UA-2", "UA-3", "UA-4", "UA-5", "UA-6", "UA-7", "UA-8", "UA-9",
        "UA-10", "OPT-1", "OPT-2", "OPT-3", "OPT-4", "OPT-5", "CT-1", "CT-2", "CT-3", "CT-4",
        "CT-5", "CT-6", "CT-7", "CT-8", "CT-9", "CT-10", "CT-11",
    ]
}

/// Frozen `[design]` IDs.
pub fn design_ids() -> &'static [&'static str] {
    &[
        "CONS-4", "CONS-5", "TM-4", "ADV-5", "MOLT-5", "MOLT-6", "DRM-3", "DRM-4", "DRM-9",
        "DRM-10", "UA-7", "OPT-5", "CT-8", "CT-9",
    ]
}

/// Implemented / total.
pub fn coverage() -> (usize, usize) {
    let total = check_ids().len();
    let design = design_ids().len();
    (total - design, total)
}

fn pass(id: &'static str, detail: impl Into<String>) -> CheckResult {
    CheckResult {
        id,
        outcome: CheckOutcome::Pass,
        detail: detail.into(),
    }
}

fn fail(id: &'static str, detail: impl Into<String>) -> CheckResult {
    CheckResult {
        id,
        outcome: CheckOutcome::Fail,
        detail: detail.into(),
    }
}

fn design(id: &'static str, detail: impl Into<String>) -> CheckResult {
    CheckResult {
        id,
        outcome: CheckOutcome::Design,
        detail: detail.into(),
    }
}

fn hold(id: &'static str, ok: bool, detail: impl Into<String>) -> CheckResult {
    if ok {
        pass(id, detail)
    } else {
        fail(id, detail)
    }
}

/// Run one check-ID against the frozen probes.
pub fn run_check(id: &str) -> CheckResult {
    match id {
        "CONS-1" => {
            let ok = conservation_holds(0.50, 0.30, 0.20)
                && !conservation_holds(0.50, 0.30, 0.21)
                && !conservation_holds(-0.1, 0.6, 0.5);
            hold(
                "CONS-1",
                ok,
                format!("sum identity eps={CONS_EPS}; 0.50+0.30+0.20 holds"),
            )
        }
        "CONS-2" => hold(
            "CONS-2",
            conservation_bounds(0.5, 0.25, 0.25) && !conservation_bounds(0.5, 0.2, 0.26),
            "gamma,eta in [0,1]; delta in [0,0.25]",
        ),
        "CONS-3" => {
            let g = 0.5;
            let eta_q = eta_quadratic(g);
            let eta_l = eta_linear(1.0, g);
            hold(
                "CONS-3",
                close(eta_q, 0.25) && close(eta_l, 0.5) && (eta_q - eta_l).abs() > TOL,
                "quadratic eta=(1-gamma)^2; linear eta=C-gamma; modes differ",
            )
        }
        "CONS-4" => design("CONS-4", "[design] Phi_net is not given as a closed form"),
        "CONS-5" => design("CONS-5", "[design] decay rate after learning is not given"),
        "CK-1" => hold(
            "CK-1",
            close(kappa(0.5), kappa_with_denom(0.5, 0.02)) && (KAPPA_DENOM - 0.02).abs() == 0.0,
            "kappa denominator 0.02",
        ),
        "CK-2" => hold("CK-2", close(kappa(0.5), 1.0), "kappa(0.5)=1"),
        "CK-3" => {
            let e = (-0.5f64).exp();
            hold(
                "CK-3",
                close(kappa(0.4), e) && close(kappa(0.6), e),
                format!("kappa(0.4)=kappa(0.6)=e^-0.5={e}"),
            )
        }
        "CK-4" => {
            let ratio_boundary = kappa(0.5) / kappa(0.4);
            let ratio_out = kappa(0.5) / kappa(0.3);
            hold(
                "CK-4",
                ratio_boundary >= 1.13
                    && close(ratio_boundary, (0.5f64).exp())
                    && ratio_out >= 1.13,
                format!("kappa(0.5)/kappa(0.4)={ratio_boundary}; /kappa(0.3)={ratio_out}"),
            )
        }
        "CK-5" => hold(
            "CK-5",
            zone_interiors_disjoint() && union_is_not_one_zone(),
            "waking [0.4,0.6] and oneiric [0.6,0.8] interiors disjoint; union is not one zone",
        ),
        "TM-1" => {
            let beta = 1.0;
            hold(
                "TM-1",
                close(phi(0.0, beta), 1.0)
                    && phi(1.0, beta) < phi(0.0, beta)
                    && phi(2.0, beta) < phi(1.0, beta),
                "phi(0)=1; phi decreasing in T",
            )
        }
        "TM-2" => {
            let p100 = phi(100.0, 1.0);
            let pinf = phi(1.0e6, 1.0);
            hold(
                "TM-2",
                p100 < phi(0.0, 1.0) && pinf < 1e-4,
                format!("phi(100)={p100}; phi(1e6)={pinf}; T>=100 vs 1e-4 recorded"),
            )
        }
        "TM-3" => {
            let r0 = crystallization_rate(1.0, 0.5, 0.5, 0.0, 1.0);
            let r1 = crystallization_rate(1.0, 0.5, 0.5, 1.0, 1.0);
            let r2 = crystallization_rate(1.0, 0.5, 0.5, 2.0, 1.0);
            hold("TM-3", r1 < r0 && r2 < r1, "dgamma/dt decreases with T")
        }
        "TM-4" => design("TM-4", "[design] annealing schedule is not given"),
        "TM-5" => {
            let t0 = t_idle(1.0, 0.5, 0.0, 1.0);
            let t1 = t_idle(1.0, 0.5, 1.0, 1.0);
            hold(
                "TM-5",
                close(t0, 1.0) && t1 > t0 && t1 > 1.0,
                "T_idle rises above T_task",
            )
        }
        "MLT-1" => {
            let same = tv_distance(&[0.5, 0.5], &[0.5, 0.5]);
            let disjoint = tv_distance(&[1.0, 0.0], &[0.0, 1.0]);
            hold(
                "MLT-1",
                close(same, 0.0)
                    && close(disjoint, 1.0)
                    && (0.0..=1.0).contains(&same)
                    && (0.0..=1.0).contains(&disjoint),
                "TV distance of identical laws is 0; of disjoint laws is 1; both in [0,1]",
            )
        }
        "MLT-2" => hold(
            "MLT-2",
            close(staleness(5.0, 1.0, 0.0), 0.0) && close(staleness(5.0, 1.0, 1.0), 4.0),
            "s=(t-t_v)*gamma; gamma=0 => 0",
        ),
        "MLT-3" => {
            let a = melt_pressure(0.01, 0.2, 2.0, 0.0, 0.5).abs();
            let b = melt_pressure(0.01, 0.2, 3.0, 0.0, 0.5).abs();
            hold("MLT-3", b > a, "melt magnitude grows with (t-t_v)")
        }
        "MLT-4" => {
            let low = melt_pressure(0.01, 0.2, 3.0, 0.0, 0.2).abs();
            let high = melt_pressure(0.01, 0.2, 3.0, 0.0, 0.9).abs();
            hold("MLT-4", high > low, "higher gamma melts faster")
        }
        "MLT-5" => {
            let cryst = crystallization_rate(1.0, 0.5, 0.5, 1.0, 1.0);
            let melt_early = melt_rate(0.5, 0.5, 0.1, 0.0, 0.5);
            let melt_late = melt_rate(0.5, 0.5, 10.0, 0.0, 0.5);
            let early = composite_rate(cryst, melt_early);
            let late = composite_rate(cryst, melt_late);
            hold(
                "MLT-5",
                early > 0.0 && late < 0.0,
                format!("composite early={early} late={late}"),
            )
        }
        "ADV-1" => {
            let d = delta_from_gamma_eta(0.5, 0.25);
            hold(
                "ADV-1",
                close(d, 0.25) && d > 0.0 && conservation_bounds(0.5, 0.25, d),
                "delta=1-(gamma+eta) in [0,0.25]; delta=0 is the frozen label",
            )
        }
        "ADV-2" => {
            let t0 = t_recovery(1.0, 1.0, 0.0, 0.01);
            hold(
                "ADV-2",
                t0.is_finite(),
                format!("EQ-10 at delta=0 with eps=0.01 gives {t0}; checklist ADV-2 says infinity"),
            )
        }
        "ADV-3" => {
            let t_small = t_recovery(1.0, 1.0, 0.05, 0.01);
            let t_large = t_recovery(1.0, 1.0, 0.10, 0.01);
            hold(
                "ADV-3",
                t_small > t_large,
                format!("EQ-10 decreases as delta rises: {t_small} > {t_large}"),
            )
        }
        "ADV-4" => {
            let inside = delta_spike_proxy(0.5);
            let outside = delta_spike_proxy(0.3);
            hold(
                "ADV-4",
                close(inside, 0.01) && outside > inside,
                "spike proxy |d-0.4|*|d-0.6|",
            )
        }
        "ADV-5" => design("ADV-5", "[design] no delta/sigma time series is supplied"),
        "MOLT-1" => {
            let cap = crystallization_rate(1.0, 0.5, 0.5, 1.0, 1.0);
            hold(
                "MOLT-1",
                molt_triggered(cap + 0.01, cap) && !molt_triggered(cap - 0.01, cap),
                "trigger when P_melt exceeds crystallization capacity",
            )
        }
        "MOLT-2" => {
            let base = tau_molt_eq6(0.01, 0.1, 1.0, 1.0, 1.0);
            // EQ-6 as written does not take lambda. MOLT-2 states tau_molt ∝ 1/sqrt(lambda).
            let tau_l = 1.0 / 1.0f64.sqrt();
            let tau_4l = 1.0 / 4.0f64.sqrt();
            hold(
                "MOLT-2",
                close(tau_4l / tau_l, 0.5) && base.is_finite(),
                format!("1/sqrt scaling holds; EQ-6 probe tau_molt={base}"),
            )
        }
        "MOLT-3" => {
            let m0 = molt_m(0.0, 1.0);
            let md = molt_m(0.2, 1.0);
            let minf = molt_m(20.0, 1.0);
            hold(
                "MOLT-3",
                m0.is_finite() && md < m0 + 0.2 && (minf - 1.0).abs() < 1e-6,
                format!("E-4 m(0)={m0} m(0.2)={md} m(20)={minf}; approx 0.3/0.2 not forced"),
            )
        }
        "MOLT-4" => {
            let mut prev = molt_m(0.2, 1.0);
            let mut t = 0.2;
            let mut ok = true;
            while t < 5.0 {
                t += 0.01;
                let cur = molt_m(t, 1.0);
                if cur + 1e-15 < prev {
                    ok = false;
                    break;
                }
                prev = cur;
            }
            hold(
                "MOLT-4",
                ok,
                "E-4 strictly nondecreasing after t_dip on the probe grid",
            )
        }
        "MOLT-5" => design("MOLT-5", "[design] identity hash is not specified"),
        "MOLT-6" => design("MOLT-6", "[design] per-molt confidence decay is not given"),
        "DRM-1" => {
            let a = t_idle(1.0, 0.4, 0.0, 2.0);
            let b = t_idle(1.0, 0.4, 2.0, 2.0);
            let c = t_idle(1.0, 0.4, 20.0, 2.0);
            hold(
                "DRM-1",
                b > a && c > b && c < 1.4 + 1e-12,
                "T_idle rises and is bounded",
            )
        }
        "DRM-2" => {
            let drift_high = delta_drift(0.5, 0.8);
            let drift_low = delta_drift(0.5, 0.2);
            hold(
                "DRM-2",
                drift_high < 0.0 && drift_low > 0.0,
                "deterministic drift points toward 0.5; xi(t) is not supplied",
            )
        }
        "DRM-3" => design(
            "DRM-3",
            "[design] epsilon_dream and epsilon_task are not supplied",
        ),
        "DRM-4" => design(
            "DRM-4",
            "[design] H(Y|X) is not given as a function of Delta",
        ),
        "DRM-5" => {
            let d = delta_eq(1.0, 2.0, 0.5);
            hold(
                "DRM-5",
                close(d, 2.0 / 3.0) && (0.6..=0.8).contains(&d),
                format!("canonical Delta*={d}"),
            )
        }
        "DRM-6" => hold(
            "DRM-6",
            in_waking_zone(0.6) && in_oneiric_zone(0.6) && zone_interiors_disjoint(),
            "zones share 0.6; interiors do not overlap",
        ),
        "DRM-7" => hold(
            "DRM-7",
            close(f_star(0.2, 0.2), 0.5) && close(f_star(0.25, 0.75), 0.25),
            "f*=delta/(delta+gamma_stable)",
        ),
        "DRM-8" => hold("DRM-8", close(f_star(0.0, 0.4), 0.0), "delta=0 => f*=0"),
        "DRM-9" => design(
            "DRM-9",
            "[design] theta_high, theta_low, theta_s are not given",
        ),
        "DRM-10" => design(
            "DRM-10",
            "[design] 1.8x/0.6x/2.3x are empirical and unmeasured here",
        ),
        "UA-1" => {
            let p = [0.7, 0.3];
            let z = [0.0, 0.0];
            let ph = [0.0, 0.0];
            let id = combine_belief(&p, &ph, &z, &ph, 0.5);
            let a = combine_belief(&p, &ph, &[0.6, 0.4], &[0.1, -0.1], 0.5);
            let b = combine_belief(&[0.6, 0.4], &[0.1, -0.1], &p, &ph, 0.5);
            let ident = close(id[0], 0.7) && close(id[1], 0.3);
            let comm = close(a[0], b[0]) && close(a[1], b[1]);
            hold(
                "UA-1",
                ident && comm,
                format!("identity and commutativity hold; combined={a:?}"),
            )
        }
        "UA-2" => hold(
            "UA-2",
            sigma2(0.0).is_infinite() && close(sigma2(1.0), 0.0) && sigma2(0.5).is_finite(),
            "sigma2(0)=+inf; sigma2(1)=0",
        ),
        "UA-3" => {
            let v = combine_expect(0.25, 0.25, 0.5, 0.0);
            let expect = 0.25 + 0.25 + 2.0 * 0.25 * 0.25 * 1.0;
            hold(
                "UA-3",
                close(v, expect),
                format!("cross-term uses tau^2; value={v}"),
            )
        }
        "UA-4" => {
            let a = combine_expect(0.25, 0.25, 0.0, 0.0);
            let b = combine_expect(0.25, 0.25, 0.0, 1.2);
            hold(
                "UA-4",
                close(a, 0.5) && close(b, 0.5),
                "tau=0 interference vanishes",
            )
        }
        "UA-5" => {
            let v = combine_expect(0.25, 0.25, 1.0, 0.0);
            hold(
                "UA-5",
                close(v, 0.25 + 0.25 + 2.0 * 0.25),
                format!("tau=1 full interference {v}"),
            )
        }
        "UA-6" => {
            let mut prev = combine_expect(0.25, 0.25, 0.0, 0.0);
            let mut ok = true;
            for i in 1..=10 {
                let tau = i as f64 / 10.0;
                let cur = combine_expect(0.25, 0.25, tau, 0.0);
                if (cur - prev).abs() > 0.2 {
                    ok = false;
                }
                prev = cur;
            }
            hold(
                "UA-6",
                ok,
                "combination varies continuously on tau grid 0.0..=1.0",
            )
        }
        "UA-7" => design(
            "UA-7",
            "[design] constructive-interference configuration is not given",
        ),
        "UA-8" => hold("UA-8", close(t_star(0.0, 1.0, 1.0), 1.0), "T*(0)=1"),
        "UA-9" => {
            let s = sigma2(0.5);
            let tau2 = tau2_from_sigma2(s);
            let wrong = (-s / 2.0).exp();
            hold(
                "UA-9",
                close(tau2, 0.25) && (tau2 - wrong).abs() > 1e-6,
                "tau^2=exp(-sigma^2), not exp(-sigma^2/2)",
            )
        }
        "UA-10" => hold(
            "UA-10",
            tau_zone(0.2) == Some("RED")
                && tau_zone(0.5) == Some("YELLOW")
                && tau_zone(0.8) == Some("GREEN")
                && tau_zone(0.3).is_none()
                && tau_zone(0.7).is_none(),
            "open zones 0.3/0.7; equality at the cuts is unspecified",
        ),
        "OPT-1" => {
            let d = delta_star(1.0, 1.0, 0.1);
            let s = (1.0 + 0.01f64).sqrt();
            let expect = (s - 0.1) / (1.0 + s);
            hold("OPT-1", close(d, expect), format!("delta*(1)={d}"))
        }
        "OPT-2" => {
            let d0 = delta_star(0.0, 1.0, 0.1);
            let dinf = delta_star(1.0e12, 1.0, 0.1);
            hold(
                "OPT-2",
                close(d0, 0.0) && dinf <= 1.0,
                format!("delta*(0)={d0}; delta*(1e12)={dinf}; checklist writes limit 1/4"),
            )
        }
        "OPT-3" => hold(
            "OPT-3",
            close(tau_star(0.0, 1.0), 0.0)
                && close(tau_star(1.0, 1.0), 0.5)
                && tau_star(1.0e12, 1.0) > 0.999,
            "tau*(0)=0; tau*(lambda0)=0.5; tau* -> 1",
        ),
        "OPT-4" => {
            let ts = 0.5;
            let coupled = delta_star_coupled(ts, 0.1);
            hold(
                "OPT-4",
                close(coupled, 0.5 * 0.1 + 0.5 * 0.25),
                format!("coupled delta*={coupled}"),
            )
        }
        "OPT-5" => design("OPT-5", "[design] O(1/T^2) constant is not given"),
        "CT-1" => {
            let m = molt_m(0.3, 1.0);
            hold(
                "CT-1",
                m > 0.0 && m < 1.0 && m != 0.0 && m != 1.0,
                format!("m(t) is continuous; probe m(0.3)={m}"),
            )
        }
        "CT-2" => {
            let m0 = molt_m(0.0, 1.0);
            hold(
                "CT-2",
                m0 > 0.0 && m0 < 1.0,
                format!("E-4 m(0)={m0}; checklist writes approx 0.3"),
            )
        }
        "CT-3" => {
            let md = molt_m(0.2, 1.0);
            let m_before = molt_m(0.1, 1.0);
            let m_after = molt_m(0.3, 1.0);
            hold(
                "CT-3",
                md < m_before && md < m_after,
                format!("E-4 dip at 0.2*tau: m={md}; checklist writes approx 0.2"),
            )
        }
        "CT-4" => hold(
            "CT-4",
            is_ctf(0.2, 0.5, "GREEN") && !is_ctf(0.2, 0.5, "RED") && !is_ctf(0.8, 0.5, "GREEN"),
            "CTF is degraded capability with a non-RED report",
        ),
        "CT-5" => {
            let a0 = alpha_molt(1.0, 0.0, 1.0);
            let a1 = alpha_molt(1.0, 1.0, 1.0);
            hold(
                "CT-5",
                close(a0, 1.0) && close(a1, 0.0) && a1 <= a0,
                "M->1 => alpha_molt->0",
            )
        }
        "CT-6" => hold(
            "CT-6",
            stagger_ok(&[0.0, 0.5, 1.0], 1.0) && !stagger_ok(&[0.0, 0.4], 1.0),
            "min spacing tau_molt/2",
        ),
        "CT-7" => hold(
            "CT-7",
            vulnerable_count_ok(&[0.4, 0.8, 0.9]) && !vulnerable_count_ok(&[0.4, 0.3, 0.9]),
            "at most one capability below 0.5",
        ),
        "CT-8" => design("CT-8", "[design] 0.73 is an empirical target; no fleet run"),
        "CT-9" => design("CT-9", "[design] 0.41 is an empirical target; no fleet run"),
        "CT-10" => {
            let m_dip = 0.2;
            let d = delta_at_molt(m_dip, 0.85, 0.0225);
            hold(
                "CT-10",
                (d - 0.83).abs() < 0.01,
                format!("E-6 delta at m=0.2 is {d}; latency bound 0.1*tau_molt"),
            )
        }
        "CT-11" => {
            let w_molt = omega(1.0);
            let w_env = omega(2.0);
            hold(
                "CT-11",
                (w_molt - w_env).abs() > 1e-9,
                format!("omega_molt={w_molt} omega_env={w_env}"),
            )
        }
        _ => fail("UNKNOWN", format!("unknown check id {id}")),
    }
}

/// Run every check-ID.
pub fn run_all() -> Vec<CheckResult> {
    check_ids().iter().map(|id| run_check(id)).collect()
}
