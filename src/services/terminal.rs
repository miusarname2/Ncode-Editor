//! Integrated terminal streaming runner, Git status/commit helpers, and Xcode pbxproj reader/writer.

use iced::futures::Stream;
use iced::stream;
use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Debug, Clone)]
pub enum TerminalEvent {
    Output(String),
    Exited(i32),
}

/// Spawns a shell command in `cwd` and streams stdout/stderr lines in real time.
pub fn run_shell_command(command: String, cwd: PathBuf) -> impl Stream<Item = TerminalEvent> {
    stream::channel(128, async move |mut sender| {
        std::thread::spawn(move || {
            #[cfg(target_os = "windows")]
            let mut cmd = {
                let mut c = Command::new("cmd");
                c.args(["/C", &command]);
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
                    "Failed to spawn command: {command}\n"
                )));
                let _ = sender.try_send(TerminalEvent::Exited(1));
                return;
            };

            if let Some(stdout) = child.stdout.take() {
                let mut s_tx = sender.clone();
                std::thread::spawn(move || {
                    let reader = BufReader::new(stdout);
                    for line in reader.lines().map_while(Result::ok) {
                        let _ = s_tx.try_send(TerminalEvent::Output(format!("{line}\n")));
                    }
                });
            }

            if let Some(stderr) = child.stderr.take() {
                let mut e_tx = sender.clone();
                std::thread::spawn(move || {
                    let reader = BufReader::new(stderr);
                    for line in reader.lines().map_while(Result::ok) {
                        let _ = e_tx.try_send(TerminalEvent::Output(format!("{line}\n")));
                    }
                });
            }

            let code = child.wait().map(|s| s.code().unwrap_or(0)).unwrap_or(1);
            let _ = sender.try_send(TerminalEvent::Exited(code));
        });
    })
}

/// Detects the best run command for the current project directory/file.
pub fn detect_run_command(root: &Path, active_file: Option<&PathBuf>) -> String {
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
            "sh" => return format!("sh \"{fname}\""),
            _ => {}
        }
    }
    if root.join("main.py").exists() {
        return "python main.py".into();
    }
    "echo \"No runnable build manifest (Cargo.toml, package.json, Package.swift) found in project.\"".into()
}

/// Runs `git status --porcelain` and returns a map of relative/canonical path -> status char ('M', 'A', '?', 'D').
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
