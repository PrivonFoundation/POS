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

/// Evidence line for the report. Values from environment files are
/// redacted: the key is shown, the value never is.
fn evidence(file: &Path, line: &str) -> String {
    let trimmed = line.trim();
    let name = file
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let is_env = name == ".env" || name.starts_with(".env.") || name.ends_with(".env");
    if is_env {
        return match trimmed.split_once('=') {
            Some((key, _)) => format!("{}=***", key.trim_end()),
            None => "***".to_string(),
        };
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

/// Insecure http:// URL, excluding exact local hosts and namespace/example
/// domains at proper domain boundaries only. The complete authority is
/// parsed first (userinfo, host, port), so tricks like
/// http://localhost@evil.com/ or http://localhost%09@evil.com/ are judged
/// by their real host, evil.com.
fn insecure_http(lower: &str) -> bool {
    const EXEMPT_DOMAINS: &[&str] = &[
        "example.com", "example.org", "example.net", "w3.org", "schema.org",
        "schemas.android.com", "schemas.microsoft.com",
        "schemas.openxmlformats.org", "schemas.xmlsoap.org",
    ];
    // Browsers strip tab/CR/LF anywhere in a URL before parsing it.
    let cleaned: String = lower
        .chars()
        .filter(|c| !matches!(c, '\t' | '\r' | '\n'))
        .collect();
    let mut rest = cleaned.as_str();
    while let Some(pos) = rest.find("http://") {
        let after = &rest[pos + 7..];
        // Browsers collapse extra slashes/backslashes after the scheme:
        // http:////evil.com/ and http://\\evil.com/ both mean evil.com.
        let after = after.trim_start_matches(['/', '\\']);
        // The authority runs until the path, query or fragment begins.
        // Everything before that is userinfo@host:port, including any
        // percent-encoding or other punctuation an attacker hides in it.
        let end = after
            .find(|c| matches!(c, '/' | '?' | '#' | '\\' | ' ' | '"' | '\'' | '<' | '>' | '`'))
            .unwrap_or(after.len());
        let authority = &after[..end];
        // Userinfo ends at the last '@'; the real host follows it.
        let hostport = authority.rsplit('@').next().unwrap_or("");
        let host = if let Some(inner) = hostport.strip_prefix('[') {
            // Bracketed IPv6 literal, e.g. [::1] or [2001:db8::1]:8080
            inner.split(']').next().unwrap_or("")
        } else {
            hostport.split(':').next().unwrap_or("")
        };
        let host = host.trim_end_matches('.');
        // A host with percent-encoding or other non-host characters is
        // never an exempt local/example host.
        let plain_host = !host.is_empty()
            && host
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '.' | '-' | ':'));
        let exempt = plain_host
            && (matches!(
                host,
                "localhost" | "127.0.0.1" | "::1" | "0:0:0:0:0:0:0:1"
                    | "::ffff:127.0.0.1"
            ) || EXEMPT_DOMAINS
                .iter()
                .any(|d| host == *d || host.ends_with(&format!(".{d}"))));
        if !exempt && !host.is_empty() {
            return true;
        }
        rest = after;
    }
    false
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
        eprintln!("pos-check-privacy: '{}' is not a directory", root.display());
        eprintln!("usage: pos-check-privacy [path-to-codebase]");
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
            if insecure_http(&lower) {
                findings.push(Finding {
                    article: "Article 1 — Privacy by Design",
                    severity: Severity::Warn,
                    name: "Insecure http:// URL",
                    file: file.clone(),
                    line: i + 1,
                    evidence: evidence(file, line),
                });
            }
        }
    }

    println!("People Open Standard — pos-check-privacy");
    println!("Scanned {} files in {}", scanned, root.display());
    println!();

    if findings.is_empty() {
        if errors.is_empty() {
            println!("No plaintext-password, browser-storage or insecure-http signals found.");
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
