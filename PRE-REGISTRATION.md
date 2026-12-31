# PRE-REGISTRATION — hermes-invariant-audit 0.1.0

**Frozen:** 2026-12-31, before the first `cargo test`, before any fixture scan.
**Source:** `docs/source/VERIFICATION_CHECKLIST_P56-60.md` sha256 `69b368a833a1766e520e89d974d2ccd26475393ea0e67b95b6642bda4c195146` (502 lines). Windows original is not modified.
**Status:** thresholds below are not moved after measurement. A failed prediction is a deliverable.
**Scope:** metric scaffolding on the checklist quantities. The crate audits those quantities. It does not endorse them. No consciousness claim is in scope.

## Check-ID census

Section 1 of the checklist names 67 check IDs:

CONS-1..5, CK-1..5, TM-1..5, MLT-1..5, ADV-1..5, MOLT-1..6, DRM-1..10, UA-1..10, OPT-1..5, CT-1..11.

N = 67.

## Partition (frozen)

Implemented means the test evaluates a closed form or a stated numeric predicate from the checklist.

`[design]` means the checklist leaves the check underspecified: a missing closed form, a missing constant, a missing time series, or an empirical target with no measurement in this crate. A `[design]` test records that status. It does not invent a formula.

`[design]` IDs (14/67):

- CONS-4 — Φ_net is named and not given as a closed form
- CONS-5 — exponential decay back is named and the rate is not given
- TM-4 — annealing is named as gradient descent on δ; no schedule is given
- ADV-5 — cross-correlation peak at τ* < 0 needs a time series the checklist does not supply
- MOLT-5 — identity hash / Kan extension is not given as an executable predicate
- MOLT-6 — ≈5 molts and θ = 0.75 are named; per-molt confidence decay is not given
- DRM-3 — 1.15·ε_task is an empirical target; no rates are supplied
- DRM-4 — V(Δ, w=0) = H(Y|X) is named; H is not given as a function of Δ
- DRM-9 — θ_high, θ_low, and θ_s are required to be distinct and are not given
- DRM-10 — 1.8× / 0.6× / 2.3× are empirical targets; no measurement is supplied
- UA-7 — constructive-interference configuration is not given
- OPT-5 — O(1/T²) is named; the constant is not given
- CT-8 — ≈0.73 is an empirical target; no fleet run is supplied
- CT-9 — ≈0.41 is an empirical target; no fleet run is supplied

Implemented target: 53/67.

## Pinned constants (exactly as the checklist states)

- κ denominator: 0.02
- σ_c: 0.1
- FWHM: 0.2
- creative / waking zone: [0.4, 0.6]
- oneiric zone: [0.6, 0.8]
- shared boundary: 0.6
- CONS-1 ε: 1e-4
- δ bound: [0, 0.25]
- τ zones: RED τ < 0.3, YELLOW 0.3 < τ < 0.7, GREEN τ > 0.7
- canonical Δ*: α=1, β=2, Δ_buffer=0.5 → (α + β·Δ_buffer)/(α+β) ≈ 0.667
- m(t) uses E-4 / EQ-20 as written, including the subtracted Gaussian dip
- MOLT-3 / CT-2 / CT-3 approximate targets m(0)≈0.3 and m(t_dip)≈0.2 are compared to E-4. The E-4 coefficients are not retuned to force those approximations.

## Pinned tolerances

- Closed-form f64 identities: abs err ≤ 1e-12
- CONS-1 sum identity: abs err ≤ 1e-4
- κ(0.4) and κ(0.6) vs e^(−0.5): abs err ≤ 1e-12
- Δ* vs 2/3: abs err ≤ 1e-12; the checklist writes ≈ 0.667

This crate is metric scaffolding on f64. It is not an exact-substrate certifier.

## Probe values frozen for closed forms that need free parameters

These probes are evaluation points. They are not claimed as paper constants.

- TM / crystallization: α = 1.0, β = 1.0, γ = 0.5, Δ = 0.5
- TM-2: T = 100 and T = 1e6, β = 1.0. φ is required to decrease in T. The numeric clause φ(100) ≤ 1e-4 is measured and recorded; β is not retuned to force that clause.
- MOLT-2 / EQ-6 probe: μ=0.01, σ0=0.1, γ_max=1.0, α=1.0, κ(Δ*)=1.0. Scaling test: λ' = 4λ must multiply τ_molt by 1/2.
- OPT-1 probe: K = 1.0, ε = 0.1
- UA combination probe: p1=0.25, p2=0.25, Δφ=0
- UA-1 identity: zero evidence vector
- CT-10 / E-6: γ_pre=0.85, η_pre=0.0225, τ_molt=1.0
- Recovery EQ-10 probe: α=1.0, κ(Δ*)=1.0, ε(σ)=0.01

## Kill battery (frozen)

K-SCAN-F1 through K-SCAN-F9: the scanner **must fire** on the seeded fixture for that failure mode. A kill holds when the named F-id fires on its fixture.

K-SCAN-CLEAN: the clean fixture **must not** fire any of F-1..F-9.

K-KAPPA-WIDTH: `kappa` evaluated with denominator 0.1 (a wrong width) **must not** pass the CK-1 / CK-3 battery that requires denominator 0.02. The mutated width is a kill violator. The battery rejects it.

K-CONS-EPS: a triple whose sum misses 1.0 by more than 1e-4 **must** fail CONS-1.

Never re-tune after the first run.

## Scanner

Grep-grade static analysis over `.rs` and `.py`. Findings print with files-scanned / files-scanned. JSON and Markdown reports.

F-10 is in the checklist and is outside this crate's F-1..F-9 scanner scope.

## Oracle cross-check (not a copy)

`cns_monitor_v3_telemetry.py` implements a subset of CONS-1, MOLT-1, MLT-2, DRM-1, CK-1. Differences frozen here:

- oracle CONS-1 tolerance is 0.001; this crate uses the checklist ε = 1e-4
- oracle κ uses 2·σ_c² with σ_c=0.1, which equals 0.02
- oracle `compute_capability_after_molt` is not E-4; this crate uses E-4
- oracle confidence_zone maps τ=0.3 to YELLOW and τ=0.7 to GREEN; the checklist leaves equality at 0.3 and 0.7 unspecified. Equality at those two points is `[design]`. The open intervals are implemented.

## What a pass would and would not show

A pass shows that the implemented closed forms match the checklist arithmetic at the frozen probes, that the scanner fires on the seeded F-1..F-9 fixtures, and that a wrong κ width is rejected.

A pass does not show that any fleet, paper, or telemetry stream satisfies the checklist. It does not endorse the checklist quantities.
