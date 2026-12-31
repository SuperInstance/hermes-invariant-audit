# RESULTS — hermes-invariant-audit 0.1.0

Measured 2026-12-31 after the pre-registration freeze.
`PRE-REGISTRATION.md` sha256 `536eb182138e5eb541e15f45eb394a0a5ee0a3731f95c3d5fff6e3814ce84fd4`.
Checklist copy sha256 `69b368a833a1766e520e89d974d2ccd26475393ea0e67b95b6642bda4c195146`.
Thresholds were not moved after the first run.

This crate audits the checklist quantities. It does not endorse them.

## Toolchains

| Toolchain | Command | Result |
|---|---|---|
| stable rustc 1.99.1 | `cargo test` | 75/75 (68 integration + 5 kill + 2 doctest) |
| stable rustc 1.99.1 | `cargo test --all-targets` | 73/73 (68 + 5; CI shape, no doctest) |
| MSRV rustc 1.70.0 | `cargo +1.70.0 test` | 75/75 |
| stable | `cargo clippy --all-targets -- -D warnings` | clean |
| stable | `cargo fmt --check` | clean |

Lib and bin unit-test binaries ran 0/0 tests each. Those zeros are included in the cargo summaries above as empty binaries, not as extra passing checks.

## Invariant coverage

Section-1 check IDs: 67/67 present.

| Outcome | Count |
|---|---|
| Pass | 53/67 |
| Fail | 0/67 |
| `[design]` | 14/67 |

Implemented: 53/67. Design: 14/67.

`[design]` IDs: CONS-4, CONS-5, TM-4, ADV-5, MOLT-5, MOLT-6, DRM-3, DRM-4, DRM-9, DRM-10, UA-7, OPT-5, CT-8, CT-9.

CLI `checks`: `pass 53/67 fail 0/67 design 14/67`.

## Recorded mismatches (formula kept; checklist wording not forced)

| ID | Measured | Checklist wording |
|---|---|---|
| MOLT-3 / CT-2 | E-4 m(0) = 0.19993290747441944 | ≈ 0.3 |
| MOLT-3 / CT-3 | E-4 m(0.2) = 0.14501539753761444 | ≈ 0.2 |
| OPT-2 | δ*(1e12) = 0.9999989000011 | limit 1/4 |
| ADV-2 | EQ-10 at δ=0, ε=0.01 gives 100 | infinity |
| TM-2 | φ(100) with β=1 is 0.009900990099009901 | ≤ ε at T≥100 |
| UA-10 | τ=0.3 and τ=0.7 return unspecified | open zones only |

E-4 coefficients were not retuned. β was not retuned.

## Kill battery

| Kill | Result |
|---|---|
| K-SCAN-F1 | fired 1/1 on `fixtures/fail/f1.rs` |
| K-SCAN-F2 | fired 1/1 on `fixtures/fail/f2.rs` |
| K-SCAN-F3 | fired 1/1 on `fixtures/fail/f3.rs` |
| K-SCAN-F4 | fired 1/1 on `fixtures/fail/f4.rs` |
| K-SCAN-F5 | fired 1/1 on `fixtures/fail/f5.rs` |
| K-SCAN-F6 | fired 1/1 on `fixtures/fail/f6.rs` |
| K-SCAN-F7 | fired 1/1 on `fixtures/fail/f7.rs` |
| K-SCAN-F8 | fired 1/1 on `fixtures/fail/f8.rs` |
| K-SCAN-F9 | fired 1/1 on `fixtures/fail/f9.rs` |
| K-SCAN-CLEAN | 0/9 modes on `fixtures/clean` (1/1 files scanned) |
| K-KAPPA-WIDTH | denominator 0.1 does not match CK-3 `e^(−0.5)` |
| K-CONS-EPS | sum miss 0.0002 and 0.01 fail CONS-1 |

Scanner on `fixtures/fail`: files-scanned 9/9, findings 9/9, modes fired 9/9.

## Oracle cross-check

`cns_monitor_v3_telemetry.py` was read as a subset oracle. It was not copied.

- oracle CONS-1 tolerance 0.001; this crate uses checklist ε = 1e-4
- oracle κ uses `2·σ_c²` with `σ_c=0.1`, which equals 0.02
- oracle capability update is not E-4
- oracle `confidence_zone` maps τ=0.3 to YELLOW and τ=0.7 to GREEN; this crate leaves those two equalities unspecified
