//! JSON and Markdown pass-fail reports. Zero third-party crates.

use crate::checks::{coverage, run_all, CheckOutcome};
use crate::scan::Finding;

/// Scanner report with denominators.
#[derive(Clone, Debug)]
pub struct ScanReport {
    /// Root that was scanned.
    pub root: String,
    /// Files scanned.
    pub files_scanned: usize,
    /// Findings.
    pub findings: Vec<Finding>,
}

impl ScanReport {
    /// Findings fired / failure modes in scope.
    pub fn fired_modes(&self) -> (usize, usize) {
        let mut modes = Vec::new();
        for f in &self.findings {
            if !modes.contains(&f.mode) {
                modes.push(f.mode);
            }
        }
        (modes.len(), 9)
    }
}

/// Render a JSON object. Strings are escaped.
pub fn render_json(report: &ScanReport) -> String {
    let (fired, modes) = report.fired_modes();
    let mut out = String::from("{\n");
    out.push_str(&format!("  \"root\": \"{}\",\n", escape(&report.root)));
    out.push_str(&format!("  \"files_scanned\": {},\n", report.files_scanned));
    out.push_str(&format!("  \"findings\": {},\n", report.findings.len()));
    out.push_str(&format!(
        "  \"modes_fired\": {},\n  \"modes_in_scope\": {},\n",
        fired, modes
    ));
    out.push_str("  \"items\": [\n");
    for (i, f) in report.findings.iter().enumerate() {
        out.push_str("    {\n");
        out.push_str(&format!("      \"mode\": \"{}\",\n", f.mode));
        out.push_str(&format!("      \"path\": \"{}\",\n", escape(&f.path)));
        out.push_str(&format!("      \"detail\": \"{}\"\n", escape(&f.detail)));
        out.push_str("    }");
        if i + 1 != report.findings.len() {
            out.push(',');
        }
        out.push('\n');
    }
    out.push_str("  ]\n}\n");
    out
}

/// Render a Markdown report, including the invariant battery.
pub fn render_markdown(report: &ScanReport) -> String {
    let (impl_n, total) = coverage();
    let (fired, modes) = report.fired_modes();
    let mut out = String::from("# hermes-invariant-audit report\n\n");
    out.push_str("Metric scaffolding on the P56-60 checklist quantities. No endorsement.\n\n");
    out.push_str(&format!(
        "- files scanned: {}/{}\n",
        report.files_scanned, report.files_scanned
    ));
    out.push_str(&format!(
        "- findings: {}/{}\n",
        report.findings.len(),
        report.files_scanned
    ));
    out.push_str(&format!("- modes fired: {fired}/{modes}\n"));
    out.push_str(&format!("- invariant coverage: {impl_n}/{total}\n\n"));
    out.push_str("## Scanner findings\n\n");
    if report.findings.is_empty() {
        out.push_str("None.\n\n");
    } else {
        for f in &report.findings {
            out.push_str(&format!("- {} `{}`: {}\n", f.mode, f.path, f.detail));
        }
        out.push('\n');
    }
    out.push_str("## Invariant battery\n\n");
    out.push_str("| id | outcome | detail |\n|---|---|---|\n");
    for r in run_all() {
        let outcome = match r.outcome {
            CheckOutcome::Pass => "PASS",
            CheckOutcome::Fail => "FAIL",
            CheckOutcome::Design => "DESIGN",
        };
        out.push_str(&format!("| {} | {} | {} |\n", r.id, outcome, r.detail));
    }
    out
}

fn escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            _ => out.push(c),
        }
    }
    out
}
