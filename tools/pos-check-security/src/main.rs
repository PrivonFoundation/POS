//! pos-check-security — People Open Standard checker (Article 2 — Security by Default).
//!
//! People Open Standard Article 2 checker: scans for hardcoded secrets, weak crypto and disabled TLS verification.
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
        article: "Article 2 — Security by Default",
        severity: Severity::Fail,
        name: "Hardcoded secret",
        needles: &["api_key =", "apikey =", "secret =", "password =", "private_key", "aws_secret", "begin rsa private key", "begin private key"],
    },
    Rule {
        article: "Article 2 — Security by Default",
        severity: Severity::Warn,
        name: "Weak crypto / insecure default",
        needles: &["md5", "sha1(", "math.random", "verify=false", "rejectunauthorized: false", "dangerously", "eval("],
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

/// Evidence line for the report. Secret values are never printed:
/// assignment values in environment files and on secret-looking lines
/// are redacted, only the key name is shown.
fn evidence(file: &Path, line: &str) -> String {
    let trimmed = line.trim();
    let lower = trimmed.to_lowercase();
    let name = file
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let is_env = name == ".env" || name.starts_with(".env.") || name.ends_with(".env");
    let secretish = [
        "api_key", "apikey", "secret", "password", "passwd", "private_key",
        "aws_secret", "access_key", "auth_token",
    ]
    .iter()
    .any(|n| lower.contains(n));
    if is_env || secretish {
        if let Some((key, _)) = trimmed.split_once('=') {
            return format!("{}=***", key.trim_end());
        }
        if secretish {
            if let Some((key, _)) = trimmed.split_once(':') {
                return format!("{}: ***", key.trim_end());
            }
        }
        if is_env {
            return "***".to_string();
        }
    }
    trimmed.chars().take(120).collect()
}

fn collect_files(dir: &Path, out: &mut Vec<PathBuf>, errors: &mut Vec<String>) {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) => {
            errors.push(format!("{}: {e}", dir.display()));
            return;
        }
    };
    for entry in entries {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                errors.push(format!("{}: {e}", dir.display()));
                continue;
            }
        };
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_lowercase();
        let file_type = match entry.file_type() {
            Ok(t) => t,
            Err(e) => {
                errors.push(format!("{}: {e}", path.display()));
                continue;
            }
        };
        // Only real directories and regular files. Never open FIFOs,
        // sockets or devices (a FIFO would block the scan), and never
        // follow symlinks (aliases duplicate findings, cycles loop).
        if file_type.is_dir() {
            if !SKIP_DIRS.contains(&name.as_str()) {
                collect_files(&path, out, errors);
            }
        } else if file_type.is_file() {
            let ext = path
                .extension()
                .map(|e| e.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            if TEXT_EXTS.contains(&ext.as_str())
                || name.starts_with("cargo")
                || name.starts_with("package")
                || name == ".env"
                || name.starts_with(".env.")
            {
                out.push(path);
            }
        }
    }
}

fn report_scan_errors(errors: &[String]) {
    if !errors.is_empty() {
        println!("Scan incomplete: {} path(s) could not be read:", errors.len());
        for e in errors {
            println!("  {e}");
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let root = args.get(1).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    if !root.is_dir() {
        eprintln!("pos-check-security: '{}' is not a directory", root.display());
        eprintln!("usage: pos-check-security [path-to-codebase]");
        return ExitCode::from(2);
    }

    let mut files = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    collect_files(&root, &mut files, &mut errors);
    files.sort();

    let mut findings: Vec<Finding> = Vec::new();
    let mut scanned = 0usize;
    for file in &files {
        let text = match fs::read_to_string(file) {
            Ok(t) => t,
            Err(e) => {
                errors.push(format!("{}: {e}", file.display()));
                continue;
            }
        };
        scanned += 1;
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
                        evidence: evidence(file, line),
                    });
                }
            }
        }
    }

    println!("People Open Standard — pos-check-security");
    println!("Scanned {} files in {}", scanned, root.display());
    println!();

    if findings.is_empty() {
        if errors.is_empty() {
            println!("No hardcoded-secret, weak-crypto or disabled-verification signals found.");
        }
        report_scan_errors(&errors);
        println!("Manual review still decides. This tool only helps people look faster.");
        return if errors.is_empty() {
            ExitCode::SUCCESS
        } else {
            ExitCode::from(2)
        };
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
    report_scan_errors(&errors);
    println!("Manual review still decides. This tool only helps people look faster.");

    if !errors.is_empty() {
        ExitCode::from(2)
    } else if fails > 0 {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}
