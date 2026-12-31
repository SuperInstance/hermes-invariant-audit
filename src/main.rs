//! CLI: scan a path and print JSON + Markdown reports.

use hermes_invariant_audit::checks::run_all;
use hermes_invariant_audit::{render_json, render_markdown, scan_path, CheckOutcome, ScanReport};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

fn main() {
    let mut args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args[0] == "-h" || args[0] == "--help" {
        eprintln!(
            "usage: hermes-invariant-audit scan <path> [--json FILE] [--md FILE]\n       hermes-invariant-audit checks"
        );
        process::exit(2);
    }
    if args[0] == "checks" {
        let mut pass = 0usize;
        let mut fail = 0usize;
        let mut design = 0usize;
        let all = run_all();
        for r in &all {
            match r.outcome {
                CheckOutcome::Pass => pass += 1,
                CheckOutcome::Fail => fail += 1,
                CheckOutcome::Design => design += 1,
            }
            println!("{} {:?} {}", r.id, r.outcome, r.detail);
        }
        println!(
            "pass {pass}/{} fail {fail}/{} design {design}/{}",
            all.len(),
            all.len(),
            all.len()
        );
        if fail > 0 {
            process::exit(1);
        }
        return;
    }
    if args[0] != "scan" || args.len() < 2 {
        eprintln!("usage: hermes-invariant-audit scan <path> [--json FILE] [--md FILE]");
        process::exit(2);
    }
    let root = PathBuf::from(&args[1]);
    let mut json_path = None;
    let mut md_path = None;
    args.drain(0..2);
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--json" && i + 1 < args.len() {
            json_path = Some(args[i + 1].clone());
            i += 2;
        } else if args[i] == "--md" && i + 1 < args.len() {
            md_path = Some(args[i + 1].clone());
            i += 2;
        } else {
            eprintln!("unknown arg {}", args[i]);
            process::exit(2);
        }
    }
    let (findings, files_scanned) = match scan_path(&root) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("scan failed: {e}");
            process::exit(1);
        }
    };
    let report = ScanReport {
        root: root.display().to_string(),
        files_scanned,
        findings,
    };
    let json = render_json(&report);
    let md = render_markdown(&report);
    if let Some(p) = json_path {
        if let Err(e) = fs::write(&p, &json) {
            eprintln!("write {p}: {e}");
            process::exit(1);
        }
    } else {
        print!("{json}");
    }
    if let Some(p) = md_path {
        if let Err(e) = fs::write(&p, &md) {
            eprintln!("write {p}: {e}");
            process::exit(1);
        }
    } else {
        print!("{md}");
    }
    println!(
        "files-scanned {}/{} findings {}/{}",
        report.files_scanned,
        report.files_scanned,
        report.findings.len(),
        report.files_scanned
    );
}
