//! pos-check-permissions — People Open Standard, Article 8: Least Privilege.
//!
//! Scans manifests and config files for sensitive permissions: microphone,
//! location, contacts, camera, SMS, call log and friends. Every sensitive
//! permission needs a human justification. The review stays manual: this
//! tool only helps people look faster.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const ARTICLE: &str = "Article 8 — Least Privilege";

struct Permission {
    name: &'static str,
    needles: &'static [&'static str],
}

const PERMISSIONS: &[Permission] = &[
    Permission { name: "Microphone", needles: &["record_audio", "nsmicrophoneusagedescription", "com.apple.security.device.microphone", "com.apple.security.device.audio-input", "microphone"] },
    Permission { name: "Fine location", needles: &["access_fine_location", "nslocationwheninuseusagedescription", "nslocationalways", "com.apple.security.personal-information.location"] },
    Permission { name: "Location", needles: &["access_coarse_location", "geolocation"] },
    Permission { name: "Contacts", needles: &["read_contacts", "write_contacts", "nscontactsusagedescription", "com.apple.security.personal-information.addressbook", "contacts"] },
    Permission { name: "Camera", needles: &["android.permission.camera", "nscamerausagedescription", "com.apple.security.device.camera", "\"camera\""] },
    Permission { name: "SMS", needles: &["read_sms", "send_sms", "receive_sms"] },
    Permission { name: "Phone calls", needles: &["call_phone", "process_outgoing_calls"] },
    Permission { name: "Call log", needles: &["read_call_log", "write_call_log"] },
    Permission { name: "Body sensors", needles: &["body_sensors", "nshealthshareusagedescription"] },
    Permission { name: "Activity recognition", needles: &["activity_recognition", "nsmotionusagedescription"] },
    Permission { name: "External storage read", needles: &["read_external_storage"] },
    Permission { name: "All-files storage access", needles: &["manage_external_storage"] },
    Permission { name: "Draw over other apps", needles: &["system_alert_window"] },
    Permission { name: "See all installed apps", needles: &["query_all_packages"] },
    Permission { name: "Accessibility service", needles: &["accessibilityservice", "bind_accessibility_service"] },
    Permission { name: "Photo library", needles: &["nsphotolibraryusagedescription", "com.apple.security.personal-information.photos-library", "read_media_images", "read_media_video"] },
    Permission { name: "Bluetooth scan/connect", needles: &["bluetooth_scan", "bluetooth_connect", "nsbluetoothalwaysusagedescription", "com.apple.security.device.bluetooth"] },
    Permission { name: "Notifications", needles: &["post_notifications"] },
];

const SKIP_DIRS: &[&str] = &[
    ".git", "node_modules", "target", "dist", "build", ".next", "vendor",
    "__pycache__", ".venv", "venv",
];

fn is_manifest(name: &str) -> bool {
    name == "androidmanifest.xml"
        || name.ends_with(".plist")
        || name.ends_with(".entitlements")
        || name == "tauri.conf.json"
        || name == "package.json"
        || name.ends_with(".toml")
        || name.ends_with(".xml")
        || name.ends_with(".json")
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
        } else if file_type.is_file() && is_manifest(&name) {
            out.push(path);
        }
    }
}

struct Finding {
    name: &'static str,
    file: PathBuf,
    line: usize,
    evidence: String,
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
        eprintln!("pos-check-permissions: '{}' is not a directory", root.display());
        eprintln!("usage: pos-check-permissions [path-to-codebase]");
        return ExitCode::from(2);
    }

    let mut files = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    collect_files(&root, &mut files, &mut errors);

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
            for perm in PERMISSIONS {
                if perm.needles.iter().any(|n| lower.contains(n)) {
                    findings.push(Finding {
                        name: perm.name,
                        file: file.clone(),
                        line: i + 1,
                        evidence: line.trim().chars().take(120).collect(),
                    });
                }
            }
        }
    }

    println!("People Open Standard — pos-check-permissions");
    println!("Scanned {} manifest/config files in {}", scanned, root.display());
    println!();

    if findings.is_empty() {
        if errors.is_empty() {
            println!("No sensitive permissions found.");
        }
        report_scan_errors(&errors);
        println!("Manual review still decides. This tool only helps people look faster.");
        return if errors.is_empty() {
            ExitCode::SUCCESS
        } else {
            ExitCode::from(2)
        };
    }

    println!("{ARTICLE}");
    for f in &findings {
        println!("  [WARN] {} — {}:{}", f.name, f.file.display(), f.line);
        println!("         {}", f.evidence);
    }

    println!();
    println!("{} sensitive permission(s) need human justification.", findings.len());
    println!("0 fail signal(s), {} warning(s).", findings.len());
    report_scan_errors(&errors);
    println!("Manual review still decides. This tool only helps people look faster.");

    if errors.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(2)
    }
}
