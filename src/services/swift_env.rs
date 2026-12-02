//! Swift installation checker.

use std::process::Command;
use std::sync::mpsc;
use std::time::Duration;

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum SwiftStatus {
    Installed(String),
    Missing,
}

/// Returns the list of swift executable candidates to probe, in priority order.
fn swift_candidates() -> Vec<String> {
    let mut candidates = vec![
        "swift".to_string(),
        "/usr/bin/swift".to_string(),
        "/usr/local/bin/swift".to_string(),
    ];

    // ~/.swiftly/bin/swift — expand ~ manually
    if let Ok(home) = std::env::var("HOME") {
        candidates.push(format!("{home}/.swiftly/bin/swift"));
    }

    // Windows: scan C:\Program Files\Swift\Toolchains\ for the latest entry
    #[cfg(target_os = "windows")]
    {
        let toolchains = std::path::Path::new(r"C:\Program Files\Swift\Toolchains");
        if toolchains.is_dir() && let Ok(entries) = std::fs::read_dir(toolchains) {
            let mut names: Vec<String> = entries
                .flatten()
                .filter(|e| e.path().is_dir())
                .map(|e| e.file_name().to_string_lossy().to_string())
                .collect();
            names.sort();
            if let Some(latest) = names.last() {
                let exe = format!(
                    r"C:\Program Files\Swift\Toolchains\{latest}\usr\bin\swift.exe"
                );
                candidates.push(exe);
            }
        }
    }

    // macOS: ask xcrun where swift lives
    #[cfg(target_os = "macos")]
    {
        if let Ok(out) = Command::new("xcrun").args(["--find", "swift"]).output() {
            let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !path.is_empty() {
                candidates.push(path);
            }
        }
    }

    candidates
}

/// Run `<candidate> --version` with a 3-second timeout.
/// Returns `Some(first_line)` on success.
fn probe_candidate(candidate: &str) -> Option<String> {
    let (tx, rx) = mpsc::channel::<Option<String>>();
    let candidate = candidate.to_string();

    std::thread::spawn(move || {
        let result = Command::new(&candidate)
            .arg("--version")
            .output();

        let value = match result {
            Ok(out) if out.status.success() => {
                // Combine stdout + stderr; swift --version writes to stderr on some platforms
                let combined = if out.stdout.is_empty() {
                    String::from_utf8_lossy(&out.stderr).to_string()
                } else {
                    String::from_utf8_lossy(&out.stdout).to_string()
                };
                combined
                    .lines()
                    .next()
                    .map(|l| l.trim().to_string())
                    .filter(|l| !l.is_empty())
            }
            _ => None,
        };

        let _ = tx.send(value);
    });

    match rx.recv_timeout(Duration::from_secs(3)) {
        Ok(Some(version)) => Some(version),
        _ => None,
    }
}

/// Synchronous Swift check — call with `Task::perform(async { check_swift() }, ...)`.
pub fn check_swift() -> SwiftStatus {
    for candidate in swift_candidates() {
        if let Some(version) = probe_candidate(&candidate) {
            return SwiftStatus::Installed(version);
        }
    }
    SwiftStatus::Missing
}

/// Opens `https://www.swift.org/install/` in the system browser.
pub fn open_swift_install_page() {
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open")
            .arg("https://www.swift.org/install/")
            .spawn();
    }
    #[cfg(target_os = "linux")]
    {
        let _ = Command::new("xdg-open")
            .arg("https://www.swift.org/install/")
            .spawn();
    }
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("cmd")
            .args(["/C", "start", "", "https://www.swift.org/install/"])
            .spawn();
    }
}
