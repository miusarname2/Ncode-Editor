//! Integrated PowerShell/shell streaming runner, process kill, Git helpers,
//! compiler issue parser, symbol extractor, and Xcode pbxproj reader/writer.

use iced::futures::Stream;
use iced::stream;
use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
pub enum TerminalEvent {
    Started(u32),
    Output(String),
    Exited(i32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IssueSeverity {
    Error,
    Warning,
}

#[derive(Debug, Clone)]
pub struct BuildIssue {
    pub file: PathBuf,
    pub rel_file: String,
    pub line: usize,
    pub col: usize,
    pub severity: IssueSeverity,
    pub message: String,
}

/// Spawns PowerShell (on Windows) or sh/bash (on Unix) in `cwd` and streams stdout/stderr live.
pub fn run_shell_command(command: String, cwd: PathBuf) -> impl Stream<Item = TerminalEvent> {
    stream::channel(128, async move |mut sender| {
        std::thread::spawn(move || {
            #[cfg(target_os = "windows")]
            let mut cmd = {
                let mut c = Command::new("powershell.exe");
                c.args(["-NoLogo", "-NoProfile", "-Command", &command]);
                c
            };
            #[cfg(not(target_os = "windows"))]
            let mut cmd = {
                let mut c = Command::new("sh");
                c.args(["-c", &command]);
                c
            };

            cmd.current_dir(&cwd)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());

            let Ok(mut child) = cmd.spawn() else {
                let _ = sender.try_send(TerminalEvent::Output(format!(
                    "Failed to spawn shell command: {command}\n"
                )));
                let _ = sender.try_send(TerminalEvent::Exited(1));
                return;
            };

            let _ = sender.try_send(TerminalEvent::Started(child.id()));

            let stdout_handle = child.stdout.take().map(|stdout| {
                let mut s_tx = sender.clone();
                std::thread::spawn(move || {
                    let reader = BufReader::new(stdout);
                    for line in reader.lines().map_while(Result::ok) {
                        let _ = s_tx.try_send(TerminalEvent::Output(format!("{line}\n")));
                    }
                })
            });

            let stderr_handle = child.stderr.take().map(|stderr| {
                let mut e_tx = sender.clone();
                std::thread::spawn(move || {
                    let reader = BufReader::new(stderr);
                    for line in reader.lines().map_while(Result::ok) {
                        let _ = e_tx.try_send(TerminalEvent::Output(format!("{line}\n")));
                    }
                })
            });

            let code = child.wait().map(|s| s.code().unwrap_or(0)).unwrap_or(1);
            if let Some(h) = stdout_handle {
                let _ = h.join();
            }
            if let Some(h) = stderr_handle {
                let _ = h.join();
            }
            let _ = sender.try_send(TerminalEvent::Exited(code));
        });
    })
}

/// Kills a running child process tree by PID.
pub fn kill_process_by_pid(pid_slot: &Arc<Mutex<Option<u32>>>) {
    if let Ok(mut guard) = pid_slot.lock()
        && let Some(pid) = guard.take()
    {
        #[cfg(target_os = "windows")]
        {
            let _ = Command::new("taskkill")
                .args(["/PID", &pid.to_string(), "/T", "/F"])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn();
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = Command::new("kill")
                .args(["-9", &pid.to_string()])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn();
        }
    }
}

/// Detects the best run command for the current project directory/file.
///
/// When `kind` is provided it takes priority over file-based heuristics.
pub fn detect_run_command(
    root: &Path,
    active_file: Option<&PathBuf>,
    kind: Option<&crate::services::project_kind::ProjectKind>,
) -> String {
    use crate::services::project_kind::ProjectKind;

    if let Some(k) = kind {
        match k {
            ProjectKind::Angular => {
                // Prefer `ng serve` via the npm script if declared, else fall back to ng serve.
                if package_json_has_script(root, "ng serve") {
                    return "npm run start".into();
                }
                return "ng serve".into();
            }
            ProjectKind::NextJs => {
                if package_json_has_script(root, "dev") {
                    return "npm run dev".into();
                }
                return "npm run build".into();
            }
            ProjectKind::NodeGeneric => return "npm start".into(),
            ProjectKind::Rust => return "cargo run".into(),
            ProjectKind::SwiftPackage => return "swift run".into(),
            ProjectKind::Python => {
                if root.join("main.py").exists() {
                    return "python main.py".into();
                }
                return "python -m main".into();
            }
            // For Xcode kinds and PlainFolder fall through to file-based logic.
            _ => {}
        }
    }

    // File-based fallbacks (also used when kind is None or unmatched).
    if root.join("Cargo.toml").exists() {
        return "cargo run".into();
    }
    if root.join("package.json").exists() {
        return "npm start".into();
    }
    if root.join("Package.swift").exists() {
        return "swift run".into();
    }
    if let Some(file) = active_file
        && let Some(ext) = file.extension().and_then(|e| e.to_str())
    {
        let fname = file.display();
        match ext {
            "py" => return format!("python \"{fname}\""),
            "js" => return format!("node \"{fname}\""),
            "ps1" => return format!("& \"{fname}\""),
            "sh" => return format!("sh \"{fname}\""),
            _ => {}
        }
    }
    if root.join("main.py").exists() {
        return "python main.py".into();
    }
    #[cfg(target_os = "windows")]
    {
        "Write-Output 'No runnable manifest (Cargo.toml, package.json, Package.swift) found.'".into()
    }
    #[cfg(not(target_os = "windows"))]
    {
        "echo 'No runnable manifest (Cargo.toml, package.json, Package.swift) found.'".into()
    }
}

/// Quick check whether `package.json` at `root` lists a given script name.
fn package_json_has_script(root: &Path, script_name: &str) -> bool {
    let Ok(text) = std::fs::read_to_string(root.join("package.json")) else {
        return false;
    };
    text.contains(&format!("\"{script_name}\""))
}

/// Initializes a new Git repository (`git init -b main`) in `root`.
pub fn git_init(root: &Path) -> Result<String, String> {
    let out = Command::new("git")
        .args(["init", "-b", "main"])
        .current_dir(root)
        .output()
        .map_err(|e| format!("Failed to run git init: {e}"))?;

    if out.status.success() {
        Ok("main".into())
    } else {
        let fallback = Command::new("git")
            .args(["init"])
            .current_dir(root)
            .output()
            .map_err(|e| format!("Failed to run git init: {e}"))?;
        if fallback.status.success() {
            Ok("master".into())
        } else {
            Err(String::from_utf8_lossy(&fallback.stderr).to_string())
        }
    }
}

/// Runs `git status --porcelain` and returns a map of path -> status char ('M', 'A', 'U', 'D').
pub fn read_git_status(root: &Path) -> HashMap<PathBuf, char> {
    let mut map = HashMap::new();
    if !root.join(".git").exists() {
        return map;
    }

    let Ok(output) = Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(root)
        .output()
    else {
        return map;
    };

    if !output.status.success() {
        return map;
    }

    let text = String::from_utf8_lossy(&output.stdout);
    for line in text.lines() {
        if line.len() < 4 {
            continue;
        }
        let code_chars: Vec<char> = line.chars().take(2).collect();
        let status = match (code_chars[0], code_chars[1]) {
            ('?', '?') => 'U',
            ('A', _) | (_, 'A') => 'A',
            ('D', _) | (_, 'D') => 'D',
            ('M', _) | (_, 'M') => 'M',
            _ => continue,
        };
        let rel = line[3..].trim().trim_matches('"');
        map.insert(root.join(rel), status);
    }
    map
}

#[derive(Debug, Clone)]
pub struct GitCommit {
    pub hash: String,
    pub message: String,
    pub author: String,
    pub time: String,
}

/// Reads recent commits via `git log -n 30`.
pub fn read_git_log(root: &Path) -> Vec<GitCommit> {
    if !root.join(".git").exists() {
        return Vec::new();
    }
    let Ok(output) = Command::new("git")
        .args(["log", "-n", "30", "--pretty=format:%h|%s|%an|%ar"])
        .current_dir(root)
        .output()
    else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&output.stdout);
    text.lines()
        .filter_map(|line| {
            let mut parts = line.splitn(4, '|');
            Some(GitCommit {
                hash: parts.next()?.to_string(),
                message: parts.next()?.to_string(),
                author: parts.next()?.to_string(),
                time: parts.next()?.to_string(),
            })
        })
        .collect()
}

/// Parses compiler/build errors & warnings from terminal output (`file:line:col: error|warning: msg`
/// and Rust `--> file:line:col` diagnostics).
pub fn parse_build_issues(output: &str, root: &Path) -> Vec<BuildIssue> {
    let mut issues = Vec::new();
    let lines: Vec<&str> = output.lines().collect();

    for (idx, &raw) in lines.iter().enumerate() {
        let line = raw.trim();

        // Format 1: file:line:col: error|warning: message (swiftc / clang / xcodebuild)
        if let Some((loc, msg_part)) = line.split_once(": error: ").or_else(|| line.split_once(": warning: ")) {
            let severity = if line.contains(": error: ") {
                IssueSeverity::Error
            } else {
                IssueSeverity::Warning
            };
            if let Some((file_str, l_num, c_num)) = parse_file_line_col(loc) {
                let full_path = resolve_issue_path(root, file_str);
                let rel = full_path
                    .strip_prefix(root)
                    .map(|p| p.to_string_lossy().to_string())
                    .unwrap_or_else(|_| file_str.to_string());
                issues.push(BuildIssue {
                    file: full_path,
                    rel_file: rel,
                    line: l_num,
                    col: c_num,
                    severity,
                    message: msg_part.trim().to_string(),
                });
                continue;
            }
        }

        // Format 2: Rust `--> src\app.rs:123:45` with preceding `error` / `warning` line
        if let Some(loc) = line.strip_prefix("--> ")
            && let Some((file_str, l_num, c_num)) = parse_file_line_col(loc)
        {
            let prev = idx.checked_sub(1).and_then(|i| lines.get(i)).copied().unwrap_or("");
            let severity = if prev.trim_start().starts_with("warning") {
                IssueSeverity::Warning
            } else {
                IssueSeverity::Error
            };
            let full_path = resolve_issue_path(root, file_str);
            let rel = full_path
                .strip_prefix(root)
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|_| file_str.to_string());
            issues.push(BuildIssue {
                file: full_path,
                rel_file: rel,
                line: l_num,
                col: c_num,
                severity,
                message: prev.trim().to_string(),
            });
        }
    }

    issues
}

fn parse_file_line_col(loc: &str) -> Option<(&str, usize, usize)> {
    let mut parts = loc.rsplitn(3, ':');
    let col_str = parts.next()?;
    let line_str = parts.next()?;
    let file_str = parts.next()?;
    let line_num = line_str.trim().parse::<usize>().ok()?;
    let col_num = col_str.trim().parse::<usize>().unwrap_or(1);
    Some((file_str.trim(), line_num, col_num))
}

fn resolve_issue_path(root: &Path, file_str: &str) -> PathBuf {
    let p = PathBuf::from(file_str);
    if p.is_absolute() {
        p
    } else {
        root.join(p)
    }
}

/// Extracts top-level symbols (`struct`, `class`, `enum`, `func`, `fn`, `def`) for the Jump Bar.
pub fn extract_symbols(text: &str, ext: &str) -> Vec<(String, usize)> {
    let mut syms = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        let t = line.trim();
        let matched = match ext {
            "swift" => ["struct ", "class ", "enum ", "protocol ", "func ", "extension "]
                .iter()
                .find_map(|kw| t.find(kw).map(|pos| &t[pos..])),
            "rs" => ["fn ", "struct ", "enum ", "trait ", "impl "]
                .iter()
                .find_map(|kw| t.find(kw).map(|pos| &t[pos..])),
            "py" => ["def ", "class "]
                .iter()
                .find_map(|kw| t.strip_prefix(kw).map(|_| t)),
            "js" | "ts" => ["function ", "class "]
                .iter()
                .find_map(|kw| t.find(kw).map(|pos| &t[pos..])),
            _ => None,
        };
        if let Some(sig) = matched {
            let clean: String = sig
                .split(['{', ':'])
                .next()
                .unwrap_or(sig)
                .trim()
                .chars()
                .take(40)
                .collect();
            if !clean.is_empty() {
                syms.push((clean, idx + 1));
            }
        }
    }
    syms
}

#[derive(Debug, Clone)]
pub struct PbxSettings {
    pub bundle_id: String,
    pub deployment_target: String,
    pub marketing_version: String,
    pub build_number: String,
    pub pbxproj_path: PathBuf,
}

pub fn load_pbx_settings(project_root: &Path, project_name: &str) -> Option<PbxSettings> {
    let pbx_path = project_root
        .join(format!("{project_name}.xcodeproj"))
        .join("project.pbxproj");
    let content = std::fs::read_to_string(&pbx_path).ok()?;

    let bundle_id = extract_pbx_value(&content, "PRODUCT_BUNDLE_IDENTIFIER")
        .unwrap_or_else(|| format!("com.example.{project_name}"));
    let deployment_target = extract_pbx_value(&content, "IPHONEOS_DEPLOYMENT_TARGET")
        .unwrap_or_else(|| "17.4".into());
    let marketing_version = extract_pbx_value(&content, "MARKETING_VERSION")
        .unwrap_or_else(|| "1.0".into());
    let build_number = extract_pbx_value(&content, "CURRENT_PROJECT_VERSION")
        .unwrap_or_else(|| "1".into());

    Some(PbxSettings {
        bundle_id,
        deployment_target,
        marketing_version,
        build_number,
        pbxproj_path: pbx_path,
    })
}

pub fn save_pbx_settings(settings: &PbxSettings) -> Result<(), String> {
    let mut content = std::fs::read_to_string(&settings.pbxproj_path)
        .map_err(|e| format!("Failed to read project.pbxproj: {e}"))?;
    content = replace_pbx_value(&content, "PRODUCT_BUNDLE_IDENTIFIER", &settings.bundle_id);
    content = replace_pbx_value(&content, "IPHONEOS_DEPLOYMENT_TARGET", &settings.deployment_target);
    content = replace_pbx_value(&content, "MARKETING_VERSION", &settings.marketing_version);
    content = replace_pbx_value(&content, "CURRENT_PROJECT_VERSION", &settings.build_number);
    std::fs::write(&settings.pbxproj_path, content)
        .map_err(|e| format!("Failed to write project.pbxproj: {e}"))
}

fn extract_pbx_value(content: &str, key: &str) -> Option<String> {
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix(key) {
            let rest = rest.trim_start();
            if let Some(val_part) = rest.strip_prefix('=') {
                let val = val_part.trim().trim_end_matches(';').trim().trim_matches('"');
                return Some(val.to_string());
            }
        }
    }
    None
}

fn replace_pbx_value(content: &str, key: &str, new_val: &str) -> String {
    let mut out = String::with_capacity(content.len());
    for line in content.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with(key) && trimmed[key.len()..].trim_start().starts_with('=') {
            let indent_len = line.len() - trimmed.len();
            let indent = &line[..indent_len];
            let formatted = if new_val.contains('.') || new_val.contains(' ') {
                format!("{indent}{key} = \"{new_val}\";")
            } else {
                format!("{indent}{key} = {new_val};")
            };
            out.push_str(&formatted);
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }
    out
}
