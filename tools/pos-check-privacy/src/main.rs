//! pos-check-privacy — People Open Standard checker (Article 1 — Privacy by Design).
//!
//! People Open Standard Article 1 checker: scans for plaintext password storage, browser storage and insecure http URLs.
//! It produces a report with file, line and evidence. The review stays
//! manual: this tool only helps people find faster whether the article
//! is respected or not.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Clone, Copy, PartialEq)]
enum Severity {
    Fail, // clear violation signal
    Warn, // needs a human look
}

struct Rule {
    article: &'static str,
    severity: Severity,
    name: &'static str,
    needles: &'static [&'static str],
}

const RULES: &[Rule] = &[
    Rule {
        article: "Article 1 — Privacy by Design",
        severity: Severity::Fail,
        name: "Plaintext password storage",
        needles: &["store password", "save password", "plaintext password", "password in plain"],
    },
    Rule {
        article: "Article 1 — Privacy by Design",
        severity: Severity::Warn,
        name: "Browser storage API",
        needles: &["localstorage", "sessionstorage", "document.cookie", "indexeddb"],
    },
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

struct Finding {
    article: &'static str,
    severity: Severity,
    name: &'static str,
    file: PathBuf,
    line: usize,
    evidence: String,
}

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
            {
                out.push(path);
            }
        }
    }
}

/// Insecure http:// URL, excluding local/dev/schema namespaces.
fn insecure_http(lower: &str) -> bool {
    let mut rest = lower;
    while let Some(pos) = rest.find("http://") {
        let after = &rest[pos + 7..];
        let host: String = after
            .chars()
            .take_while(|c| c.is_alphanumeric() || matches!(c, '.' | '-' | ':'))
            .collect();
        let excluded = host.starts_with("localhost")
            || host.starts_with("127.0.0.1")
            || host.contains("example")
            || host.ends_with("w3.org")
            || host.contains("schema");
        if !excluded && !host.is_empty() {
            return true;
        }
        rest = after;
    }
    false
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let root = args.get(1).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    if !root.is_dir() {
        eprintln!("pos-check-privacy: '{}' is not a directory", root.display());
        eprintln!("usage: pos-check-privacy [path-to-codebase]");
        return ExitCode::from(2);
    }

    let mut files = Vec::new();
    collect_files(&root, &mut files);
    files.sort();

    let mut findings: Vec<Finding> = Vec::new();
    for file in &files {
        let text = match fs::read_to_string(file) {
            Ok(t) => t,
            Err(_) => continue,
        };
        for (i, line) in text.lines().enumerate() {
            let lower = line.to_lowercase();
            for rule in RULES {
                if rule.needles.iter().any(|n| lower.contains(n)) {
                    findings.push(Finding {
                        article: rule.article,
                        severity: rule.severity,
                        name: rule.name,
                        file: file.clone(),
                        line: i + 1,
                        evidence: line.trim().chars().take(120).collect(),
                    });
                }
            }
            if insecure_http(&lower) {
                findings.push(Finding {
                    article: "Article 1 — Privacy by Design",
                    severity: Severity::Warn,
                    name: "Insecure http:// URL",
                    file: file.clone(),
                    line: i + 1,
                    evidence: line.trim().chars().take(120).collect(),
                });
            }
        }
    }

    println!("People Open Standard — pos-check-privacy");
    println!("Scanned {} files in {}", files.len(), root.display());
    println!();

    if findings.is_empty() {
        println!("No plaintext-password, browser-storage or insecure-http signals found.");
        println!("Manual review still decides. This tool only helps people look faster.");
        return ExitCode::SUCCESS;
    }

    let mut current = "";
    for f in &findings {
        if f.article != current {
            current = f.article;
            println!("{current}");
        }
        let mark = match f.severity {
            Severity::Fail => "FAIL",
            Severity::Warn => "WARN",
        };
        println!("  [{mark}] {} — {}:{}", f.name, f.file.display(), f.line);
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
