//! SigmaOS-tools-skyvia — integration package mapping DSL CLI.
//!
//! Spec file lines:
//!   package <name...>                    package name (rest of line)
//!   map <src> -> <tgt> [transform=<t>]   field mapping
//! Prints package summary and each mapping's describe() output.

use std::io::Write;
use std::process::ExitCode;
use tools_skyvia::{FieldMapping, IntegrationPackage};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 2 || args[0] != "package" {
        eprintln!("usage: skyvia package <spec-file>");
        return ExitCode::from(2);
    }
    let text = match std::fs::read_to_string(&args[1]) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error reading {}: {e}", args[1]);
            return ExitCode::FAILURE;
        }
    };
    let mut pkg = IntegrationPackage::default();
    for (lineno, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let err = |m: &str| {
            eprintln!("{}:{}: {m}", args[1], lineno + 1);
            ExitCode::FAILURE
        };
        if let Some(rest) = line.strip_prefix("package ") {
            pkg.name = rest.trim().to_string();
            continue;
        }
        let Some(rest) = line.strip_prefix("map ") else {
            return err("expected 'package <name>' or 'map <src> -> <tgt> [transform=<t>]'");
        };
        let mut transform = None;
        let mut mapping_part = rest;
        if let Some((m, t)) = rest.split_once(" transform=") {
            mapping_part = m;
            transform = Some(t.trim().to_string());
        }
        let Some((src, tgt)) = mapping_part.split_once("->") else {
            return err("mapping needs '->' separator");
        };
        let (src, tgt) = (src.trim(), tgt.trim());
        if src.is_empty() || tgt.is_empty() {
            return err("empty source or target field");
        }
        let mut m = FieldMapping::direct(src, tgt);
        if let Some(t) = transform {
            m = m.with_transform(&t);
        }
        pkg.add_mapping(m);
    }
    let out = std::io::stdout();
    let mut w = out.lock();
    writeln!(
        w,
        "package '{}' mappings={} transformed={}",
        pkg.name,
        pkg.mapping_count(),
        pkg.transformed_count()
    )
    .ok();
    for m in &pkg.mappings {
        writeln!(w, "  {}", m.describe()).ok();
    }
    ExitCode::SUCCESS
}
