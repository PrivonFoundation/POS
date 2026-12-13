//! pos-check-opensource — People Open Standard, Article 7: Open Source.
//!
//! Checks that a codebase is really open source: a LICENSE file at the
//! root, a recognizable open-source license inside it, a license field
//! in the package manifest, and no proprietary markers in the text.
//! The review stays manual: this tool only helps people look faster.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const ARTICLE: &str = "Article 7 — Open Source";

#[derive(Clone, Copy, PartialEq)]
enum Severity {
    Fail,
    Warn,
}

struct Finding {
    severity: Severity,
    name: String,
    location: String,
    evidence: String,
}

const LICENSE_NAMES: &[(&str, &[&str])] = &[
    ("AGPL", &["gnu affero general public license", "agpl"]),
    ("LGPL", &["gnu lesser general public license", "lgpl"]),
    ("GPL", &["gnu general public license", "gpl"]),
    ("Apache", &["apache license", "apache-2.0", "apache 2.0"]),
    ("MIT", &["mit license", "permission is hereby granted, free of charge"]),
    ("BSD", &["bsd license", "redistribution and use in source and binary forms"]),
    ("MPL", &["mozilla public license", "mpl-2.0", "mpl 2.0"]),
    ("EUPL", &["european union public licence", "european union public license", "eupl"]),
    ("Unlicense", &["unlicense", "free and unencumbered software released into the public domain"]),
    ("ISC", &["isc license"]),
];

const PROPRIETARY: &[&str] = &[
    "all rights reserved",
    "proprietary and confidential",
    "do not distribute",
];

const SKIP_DIRS: &[&str] = &[
    ".git", "node_modules", "target", "dist", "build", ".next", "vendor",
    "__pycache__", ".venv", "venv",
];

const TEXT_EXTS: &[&str] = &[
    "rs", "js", "ts", "tsx", "jsx", "json", "toml", "yaml", "yml", "html",
    "htm", "xml", "gradle", "kt", "java", "py", "go", "swift", "m", "mm",
    "c", "h", "cpp", "cs", "rb", "php", "md", "txt", "lock", "plist",
    "properties", "cfg", "ini", "env",
];

fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_lowercase();
        if path.is_dir() {
            if !SKIP_DIRS.contains(&name.as_str()) {
                collect_files(&path, out);
            }
        } else {
            let ext = path
                .extension()
                .map(|e| e.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            if TEXT_EXTS.contains(&ext.as_str())
                || name.starts_with("cargo")
                || name.starts_with("package")
                || name.starts_with("license")
                || name.starts_with("licence")
                || name.starts_with("copying")
            {
                out.push(path);
            }
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let root = args.get(1).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    if !root.is_dir() {
        eprintln!("pos-check-opensource: '{}' is not a directory", root.display());
        eprintln!("usage: pos-check-opensource [path-to-codebase]");
        return ExitCode::from(2);
    }

    let mut findings: Vec<Finding> = Vec::new();
    let mut detected: Option<&str> = None;

    // 1. LICENSE file at repo root
    let mut license_path: Option<PathBuf> = None;
    if let Ok(entries) = fs::read_dir(&root) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            let stem = name.split('.').next().unwrap_or("");
            if entry.path().is_file()
                && (stem == "license" || stem == "licence" || stem == "copying")
            {
                license_path = Some(entry.path());
                break;
            }
        }
    }

    match &license_path {
        None => findings.push(Finding {
            severity: Severity::Fail,
            name: "No license file".into(),
            location: root.display().to_string(),
            evidence: "no LICENSE, LICENCE or COPYING file at the repository root".into(),
        }),
        Some(path) => {
            let text = fs::read_to_string(path).unwrap_or_default().to_lowercase();
            for (name, needles) in LICENSE_NAMES {
                if needles.iter().any(|n| text.contains(n)) {
                    detected = Some(name);
                    break;
                }
            }
            if detected.is_none() {
                findings.push(Finding {
                    severity: Severity::Warn,
                    name: "Unrecognized license".into(),
                    location: path.display().to_string(),
                    evidence: "license file exists but names no known open-source license".into(),
                });
            }
        }
    }

    // 2. License field in package manifests
    for manifest in ["Cargo.toml", "package.json", "pyproject.toml"] {
        let path = root.join(manifest);
        if let Ok(text) = fs::read_to_string(&path) {
            let lower = text.to_lowercase();
            let has_field = lower.contains("license =")
                || lower.contains("license=")
                || lower.contains("\"license\"")
                || lower.contains("license :")
                || lower.contains("license:");
            if !has_field {
                findings.push(Finding {
                    severity: Severity::Warn,
                    name: "No license field in manifest".into(),
                    location: path.display().to_string(),
                    evidence: format!("{manifest} declares no license"),
                });
            }
        }
    }

    // 3. Proprietary markers anywhere in text files
    let mut files = Vec::new();
    collect_files(&root, &mut files);
    for file in &files {
        let text = match fs::read_to_string(file) {
            Ok(t) => t,
            Err(_) => continue,
        };
        for (i, line) in text.lines().enumerate() {
            let lower = line.to_lowercase();
            if PROPRIETARY.iter().any(|n| lower.contains(n)) {
                findings.push(Finding {
                    severity: Severity::Fail,
                    name: "Proprietary marker".into(),
                    location: format!("{}:{}", file.display(), i + 1),
                    evidence: line.trim().chars().take(120).collect(),
                });
            }
        }
    }

    println!("People Open Standard — pos-check-opensource");
    println!("Scanned {} files in {}", files.len(), root.display());
    if let Some(name) = detected {
        println!("Detected license: {name}");
    }
    println!();

    if findings.is_empty() {
        println!("Open source license present and recognized. No proprietary markers found.");
        println!("Manual review still decides. This tool only helps people look faster.");
        return ExitCode::SUCCESS;
    }

    println!("{ARTICLE}");
    for f in &findings {
        let mark = match f.severity {
            Severity::Fail => "FAIL",
            Severity::Warn => "WARN",
        };
        println!("  [{mark}] {} — {}", f.name, f.location);
        println!("         {}", f.evidence);
    }

    let fails = findings.iter().filter(|f| f.severity == Severity::Fail).count();
    let warns = findings.len() - fails;
    println!();
    println!("{fails} fail signal(s), {warns} warning(s).");
    println!("Manual review still decides. This tool only helps people look faster.");

    if fails > 0 {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}
