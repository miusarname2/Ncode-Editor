//! Git cloning service with real-time progress parsing.

use iced::futures::Stream;
use iced::futures::channel::mpsc;
use iced::stream;
use std::io::Read;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Clone)]
pub struct GitHubRepo {
    pub name: String,
    pub owner: String,
    pub updated_at: String,
    pub clone_url: String,
}

/// Fetches public repositories for a GitHub username via the GitHub REST API.
pub async fn fetch_github_repos(username: String) -> Result<Vec<GitHubRepo>, String> {
    let user = username.trim().to_string();
    if user.is_empty() {
        return Err("Enter a GitHub username.".into());
    }

    let url = format!(
        "https://api.github.com/users/{}/repos?sort=updated&per_page=30",
        user
    );

    let output = Command::new("curl")
        .args(["-s", "-f", "-A", "Ncode-IDE", &url])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| format!("Failed to invoke curl: {e}"))?;

    if !output.status.success() {
        return Err(format!("Could not fetch repos for GitHub user '{user}'."));
    }

    let body = String::from_utf8_lossy(&output.stdout);
    Ok(parse_github_repos_json(&body))
}

fn parse_github_repos_json(json: &str) -> Vec<GitHubRepo> {
    let mut repos = Vec::new();
    let mut depth = 0i32;
    let mut in_string = false;
    let mut escape = false;
    let mut obj_start = None;

    for (i, ch) in json.char_indices() {
        if escape {
            escape = false;
            continue;
        }
        if in_string {
            if ch == '\\' {
                escape = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        match ch {
            '"' => in_string = true,
            '{' => {
                if depth == 0 {
                    obj_start = Some(i);
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 0
                    && let Some(start) = obj_start.take()
                {
                    let obj = &json[start..=i];
                    if let (Some(name), Some(clone_url)) = (
                        extract_json_str(obj, "\"name\":"),
                        extract_json_str(obj, "\"clone_url\":"),
                    ) {
                        let owner = extract_json_str(obj, "\"login\":")
                            .unwrap_or_else(|| "GitHub".into());
                        let updated_raw = extract_json_str(obj, "\"updated_at\":")
                            .unwrap_or_default();
                        let updated_at = updated_raw
                            .split('T')
                            .next()
                            .unwrap_or(&updated_raw)
                            .to_string();
                        repos.push(GitHubRepo {
                            name,
                            owner,
                            updated_at,
                            clone_url,
                        });
                    }
                }
            }
            _ => {}
        }
    }
    repos
}

fn extract_json_str(obj: &str, key: &str) -> Option<String> {
    let pos = obj.find(key)?;
    let rest = obj[pos + key.len()..].trim_start();
    let after_quote = rest.strip_prefix('"')?;
    let mut out = String::new();
    let mut esc = false;
    for ch in after_quote.chars() {
        if esc {
            out.push(ch);
            esc = false;
        } else if ch == '\\' {
            esc = true;
        } else if ch == '"' {
            return Some(out);
        } else {
            out.push(ch);
        }
    }
    None
}

#[derive(Debug, Clone)]
pub enum CloneEvent {
    Progress { percent: f32, stage: String },
    Finished(PathBuf),
    Failed(String),
    Cancelled,
}

/// Extracts a clean repository folder name from a Git URL.
pub fn repo_name_from_url(url: &str) -> Option<String> {
    let trimmed = url.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return None;
    }

    let last = trimmed.rsplit(['/', ':']).next()?;
    let name = last.strip_suffix(".git").unwrap_or(last).trim();
    if name.is_empty() {
        None
    } else {
        Some(name.to_string())
    }
}

/// Suggests a default parent directory where cloned repositories are stored.
pub fn default_clone_parent() -> PathBuf {
    if let Some(home) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) {
        PathBuf::from(home).join("Projects")
    } else {
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
    }
}

/// Spawns `git clone --progress` on a background thread and streams progress updates.
pub fn clone_repository(
    url: String,
    parent_dir: PathBuf,
    folder_name: String,
    cancel_flag: Arc<AtomicBool>,
) -> impl Stream<Item = CloneEvent> {
    stream::channel(64, async move |mut sender| {
        std::thread::spawn(move || {
            run_clone(&url, &parent_dir, &folder_name, &cancel_flag, &mut sender);
        });
    })
}

fn send_event(sender: &mut mpsc::Sender<CloneEvent>, event: CloneEvent) {
    let _ = sender.try_send(event);
}

fn run_clone(
    url: &str,
    parent_dir: &PathBuf,
    folder_name: &str,
    cancel_flag: &AtomicBool,
    sender: &mut mpsc::Sender<CloneEvent>,
) {
    let url = url.trim();
    let folder_name = folder_name.trim();

    if url.is_empty() {
        send_event(sender, CloneEvent::Failed("Repository URL cannot be empty.".into()));
        return;
    }
    if folder_name.is_empty() {
        send_event(sender, CloneEvent::Failed("Folder name cannot be empty.".into()));
        return;
    }

    if let Err(err) = std::fs::create_dir_all(parent_dir) {
        send_event(
            sender,
            CloneEvent::Failed(format!("Could not create destination folder: {err}")),
        );
        return;
    }

    let target_dir = parent_dir.join(folder_name);
    if target_dir.exists() {
        let is_empty = std::fs::read_dir(&target_dir)
            .map(|mut d| d.next().is_none())
            .unwrap_or(false);
        if !is_empty {
            send_event(
                sender,
                CloneEvent::Failed(format!(
                    "Destination '{}' already exists and is not empty.",
                    target_dir.display()
                )),
            );
            return;
        }
    }

    send_event(
        sender,
        CloneEvent::Progress {
            percent: 6.0,
            stage: "Connecting to GitHub...".into(),
        },
    );

    let mut child = match Command::new("git")
        .arg("clone")
        .arg("--progress")
        .arg(url)
        .arg(&target_dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(err) => {
            send_event(
                sender,
                CloneEvent::Failed(format!("Could not launch git: {err}")),
            );
            return;
        }
    };

    let mut stderr = match child.stderr.take() {
        Some(stderr) => stderr,
        None => {
            let _ = child.kill();
            send_event(sender, CloneEvent::Failed("Failed to capture git output.".into()));
            return;
        }
    };

    let mut buffer = [0u8; 512];
    let mut line = String::new();
    let mut last_error_line = String::new();
    let mut highest_percent: f32 = 8.0;

    loop {
        if cancel_flag.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            if target_dir.exists() {
                let _ = std::fs::remove_dir_all(&target_dir);
            }
            send_event(sender, CloneEvent::Cancelled);
            return;
        }

        match stderr.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => {
                let chunk = String::from_utf8_lossy(&buffer[..n]);
                for ch in chunk.chars() {
                    if ch == '\r' || ch == '\n' {
                        let trimmed = line.trim();
                        if !trimmed.is_empty() {
                            if let Some((pct, stage)) = parse_git_progress(trimmed) {
                                if pct > highest_percent {
                                    highest_percent = pct;
                                }
                                send_event(
                                    sender,
                                    CloneEvent::Progress {
                                        percent: highest_percent,
                                        stage,
                                    },
                                );
                            } else {
                                last_error_line = trimmed.to_string();
                            }
                        }
                        line.clear();
                    } else {
                        line.push(ch);
                    }
                }
            }
            Err(err) => {
                let _ = child.kill();
                send_event(sender, CloneEvent::Failed(format!("Git read error: {err}")));
                return;
            }
        }
    }

    if cancel_flag.load(Ordering::Relaxed) {
        let _ = child.wait();
        if target_dir.exists() {
            let _ = std::fs::remove_dir_all(&target_dir);
        }
        send_event(sender, CloneEvent::Cancelled);
        return;
    }

    match child.wait() {
        Ok(status) if status.success() => {
            send_event(
                sender,
                CloneEvent::Progress {
                    percent: 100.0,
                    stage: "Repository cloned successfully.".into(),
                },
            );
            send_event(sender, CloneEvent::Finished(target_dir));
        }
        Ok(_) => {
            let msg = if last_error_line.is_empty() {
                "git clone failed. Check the repository URL and network access.".into()
            } else {
                last_error_line
            };
            send_event(sender, CloneEvent::Failed(msg));
        }
        Err(err) => {
            send_event(sender, CloneEvent::Failed(format!("git process error: {err}")));
        }
    }
}

/// Maps `git clone --progress` phases to a smooth 0..100 progress percentage.
fn parse_git_progress(line: &str) -> Option<(f32, String)> {
    if line.starts_with("Cloning into") {
        return Some((10.0, "Preparing repository...".into()));
    }

    let pct = extract_percent(line);

    if line.contains("Counting objects:") {
        let p = 12.0 + pct.unwrap_or(100.0) * 0.13;
        return Some((p, clean_stage(line)));
    }
    if line.contains("Compressing objects:") {
        let p = 25.0 + pct.unwrap_or(100.0) * 0.15;
        return Some((p, clean_stage(line)));
    }
    if line.contains("Receiving objects:") {
        let p = 40.0 + pct.unwrap_or(0.0) * 0.45;
        return Some((p, clean_stage(line)));
    }
    if line.contains("Resolving deltas:") {
        let p = 85.0 + pct.unwrap_or(0.0) * 0.14;
        return Some((p, clean_stage(line)));
    }
    if line.contains("Updating files:") {
        let p = 95.0 + pct.unwrap_or(0.0) * 0.05;
        return Some((p, clean_stage(line)));
    }

    None
}

fn extract_percent(line: &str) -> Option<f32> {
    let idx = line.find('%')?;
    let prefix = &line[..idx];
    let digits: String = prefix
        .chars()
        .rev()
        .take_while(|c| c.is_ascii_digit())
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    digits.parse::<f32>().ok()
}

fn clean_stage(line: &str) -> String {
    line.strip_prefix("remote:")
        .unwrap_or(line)
        .trim()
        .to_string()
}
