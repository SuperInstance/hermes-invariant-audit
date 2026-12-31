//! Grep-grade static analysis for checklist failure modes F-1..F-9.

use std::fs;
use std::path::{Path, PathBuf};

/// One scanner finding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// Failure-mode id, F-1..F-9.
    pub mode: &'static str,
    /// File path as scanned.
    pub path: String,
    /// Why the smell fired.
    pub detail: String,
}

/// Scan a file or directory. Returns findings and the files-scanned count.
pub fn scan_path(root: &Path) -> std::io::Result<(Vec<Finding>, usize)> {
    let mut files = Vec::new();
    collect_sources(root, &mut files)?;
    files.sort();
    let mut findings = Vec::new();
    for path in &files {
        let text = fs::read_to_string(path)?;
        let shown = path.display().to_string();
        findings.extend(scan_text(&shown, &text));
    }
    Ok((findings, files.len()))
}

fn collect_sources(path: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    if path.is_file() {
        if is_source(path) {
            out.push(path.to_path_buf());
        }
        return Ok(());
    }
    if path.is_dir() {
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let p = entry.path();
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name == "target" || name == ".git" {
                continue;
            }
            collect_sources(&p, out)?;
        }
    }
    Ok(())
}

fn is_source(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|e| e.to_str()),
        Some("rs") | Some("py")
    )
}

/// Scan one source text for F-1..F-9.
pub fn scan_text(path: &str, text: &str) -> Vec<Finding> {
    let mut out = Vec::new();
    let lower = text.to_ascii_lowercase();
    if f1(text, &lower) {
        out.push(finding("F-1", path, "gamma/eta arithmetic without delta"));
    }
    if f2(text, &lower) {
        out.push(finding(
            "F-2",
            path,
            "crystallization uses (1+beta*T) rather than 1/(1+beta*T)",
        ));
    }
    if f3(text, &lower) {
        out.push(finding(
            "F-3",
            path,
            "single creative zone spans [0.4, 0.8] or reuses one bracket",
        ));
    }
    if f4(text, &lower) {
        out.push(finding(
            "F-4",
            path,
            "t_v / last validation is not reset on molt",
        ));
    }
    if f5(text, &lower) {
        out.push(finding("F-5", path, "kappa denominator is not 0.02"));
    }
    if f6(text, &lower) {
        out.push(finding(
            "F-6",
            path,
            "anomaly_score is the present-time delta snapshot",
        ));
    }
    if f7(text, &lower) {
        out.push(finding("F-7", path, "status set GREEN at shell swap"));
    }
    if f8(text, &lower) {
        out.push(finding(
            "F-8",
            path,
            "identical fleet conservation constants and no stagger",
        ));
    }
    if f9(text, &lower) {
        out.push(finding("F-9", path, "dream phase uses w=1 creative value"));
    }
    out
}

fn finding(mode: &'static str, path: &str, detail: &str) -> Finding {
    Finding {
        mode,
        path: path.to_string(),
        detail: detail.to_string(),
    }
}

fn f1(text: &str, lower: &str) -> bool {
    let has_gamma = lower.contains("gamma");
    let has_eta = lower.contains("eta");
    let has_delta = lower.contains("delta");
    let adds = text.contains("gamma + eta") || text.contains("gamma+eta");
    has_gamma && has_eta && adds && !has_delta
}

fn f2(text: &str, lower: &str) -> bool {
    let cryst = lower.contains("crystalliz");
    let inverted = text.contains("1.0 + beta")
        || text.contains("1 + beta")
        || text.contains("1+beta")
        || text.contains("1.0+beta");
    let reciprocal = text.contains("1.0 / (1")
        || text.contains("1/(1")
        || text.contains("1.0/(1")
        || text.contains("1 / (1");
    cryst && inverted && !reciprocal
}

fn f3(text: &str, lower: &str) -> bool {
    let union = text.contains("0.4, 0.8")
        || text.contains("0.4,0.8")
        || text.contains("(0.4, 0.8)")
        || text.contains("[0.4, 0.8]");
    let reused = lower.contains("creative_zone")
        && text.contains("0.4")
        && text.contains("0.6")
        && !text.contains("0.8")
        && lower.contains("dream");
    union || reused
}

fn f4(text: &str, lower: &str) -> bool {
    let stamp = lower.contains("t_v")
        || lower.contains("last_validation")
        || lower.contains("last_validated_at");
    let molt = lower.contains("molt");
    if !(stamp && molt) {
        return false;
    }
    let resets = text.matches("t_v =").count()
        + text.matches("t_v=").count()
        + text.matches("last_validation =").count()
        + text.matches("last_validation_time =").count();
    resets <= 1
}

fn f5(text: &str, lower: &str) -> bool {
    if !lower.contains("kappa") && !lower.contains("creative_zone_kernel") {
        return false;
    }
    let wrong = text.contains("/ 0.1")
        || text.contains("/0.1")
        || text.contains("0.085")
        || text.contains("/ 0.01")
        || text.contains("/0.01");
    let right = text.contains("0.02");
    wrong && !right
}

fn f6(text: &str, lower: &str) -> bool {
    if !lower.contains("anomaly_score") {
        return false;
    }
    let snapshot = text.contains("anomaly_score = current_delta")
        || text.contains("anomaly_score=current_delta")
        || text.contains("anomaly_score = delta")
        || text.contains("anomaly_score=delta");
    let series = lower.contains("fft") || lower.contains("time_series") || lower.contains("window");
    snapshot && !series
}

fn f7(text: &str, lower: &str) -> bool {
    let swap =
        lower.contains("shell_swap") || lower.contains("shell swap") || lower.contains("new_shell");
    let green =
        text.contains("GREEN") || text.contains("\"GREEN\"") || lower.contains("status = green");
    swap && green
}

fn f8(text: &str, lower: &str) -> bool {
    if !lower.contains("conservation_constant") {
        return false;
    }
    let stagger = lower.contains("stagger");
    let count = text.matches("conservation_constant").count();
    count >= 2 && !stagger
}

fn f9(text: &str, lower: &str) -> bool {
    let dream = lower.contains("dream");
    let w1 = text.contains("w = 1") || text.contains("w=1") || text.contains("w =1");
    let value = lower.contains("creative_value");
    dream && w1 && value
}
