//! Project-kind detection: identifies what type of project lives at a given root directory.

use std::path::Path;

/// High-level project kind inferred from files present at the root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectKind {
    XcodeWorkspace,
    XcodeProject,
    SwiftPackage,
    Angular,
    NextJs,
    NodeGeneric,
    Rust,
    Python,
    PlainFolder,
}

impl ProjectKind {
    /// Human-readable label suitable for display in a UI.
    pub fn label(&self) -> &'static str {
        match self {
            Self::XcodeWorkspace => "Xcode Workspace",
            Self::XcodeProject => "Xcode Project",
            Self::SwiftPackage => "Swift Package",
            Self::Angular => "Angular",
            Self::NextJs => "Next.js",
            Self::NodeGeneric => "Node / npm",
            Self::Rust => "Rust",
            Self::Python => "Python",
            Self::PlainFolder => "Local folder",
        }
    }

    /// Returns `true` for Xcode and Swift-based project types.
    pub fn is_swift(&self) -> bool {
        matches!(
            self,
            Self::XcodeWorkspace | Self::XcodeProject | Self::SwiftPackage
        )
    }
}

/// Result of running [`detect_project_kind`].
pub struct ProjectDetection {
    /// The dominant project kind (first match in priority order).
    pub primary: ProjectKind,
    /// All other project kinds also detected at the root (excludes `primary`).
    pub also: Vec<ProjectKind>,
    /// `true` when primary is a Swift type **and** at least one `.swift` file contains
    /// `import SwiftUI`.
    pub swiftui: bool,
}

// ---------------------------------------------------------------------------
// Detection helpers
// ---------------------------------------------------------------------------

/// Directories to skip while scanning for `.xcodeproj` bundles.
const SKIP_DIRS: &[&str] = &[
    "node_modules",
    ".git",
    "build",
    "DerivedData",
    "target",
    "Pods",
    ".build",
];

/// Returns `true` if `root` contains any direct child whose name ends with `.xcworkspace`
/// and that child is a directory.
fn has_xcworkspace(root: &Path) -> bool {
    let Ok(rd) = std::fs::read_dir(root) else {
        return false;
    };
    for entry in rd.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.ends_with(".xcworkspace") && entry.path().is_dir() {
            return true;
        }
    }
    false
}

/// Returns `true` if a `.xcodeproj` directory is found within `root` up to `depth` ≤ 2.
/// Skips directories listed in [`SKIP_DIRS`].  Uses a budget counter to cap total entries
/// inspected.
fn has_xcodeproj(root: &Path, budget: &mut usize) -> bool {
    find_xcodeproj(root, 0, budget)
}

fn find_xcodeproj(dir: &Path, depth: usize, budget: &mut usize) -> bool {
    if depth > 2 {
        return false;
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return false;
    };
    for entry in rd.flatten() {
        if *budget == 0 {
            return false;
        }
        *budget -= 1;
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        let path = entry.path();
        if path.is_dir() {
            if name_str.ends_with(".xcodeproj") {
                return true;
            }
            if SKIP_DIRS.contains(&&*name_str) {
                continue;
            }
            if find_xcodeproj(&path, depth + 1, budget) {
                return true;
            }
        }
    }
    false
}

/// Checks whether `package.json` at `root` contains a script entry named `script_name`.
fn package_json_has_script(root: &Path, script_name: &str) -> bool {
    let Ok(text) = std::fs::read_to_string(root.join("package.json")) else {
        return false;
    };
    // A quick substring search is sufficient; we don't need a full JSON parse.
    text.contains(&format!("\"{script_name}\""))
}

// ---------------------------------------------------------------------------
// SwiftUI scan
// ---------------------------------------------------------------------------

/// Scans up to `max_files` `.swift` files found under `root`, reading up to `max_bytes`
/// bytes from each. Returns `true` if any file contains `import SwiftUI`.
fn scan_swiftui(root: &Path, max_files: usize, max_bytes: usize) -> bool {
    let mut found = 0usize;
    scan_swiftui_inner(root, max_files, max_bytes, &mut found)
}

fn scan_swiftui_inner(dir: &Path, max_files: usize, max_bytes: usize, found: &mut usize) -> bool {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return false;
    };
    for entry in rd.flatten() {
        if *found >= max_files {
            return false;
        }
        let path = entry.path();
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if path.is_dir() {
            if SKIP_DIRS.contains(&&*name_str) {
                continue;
            }
            if scan_swiftui_inner(&path, max_files, max_bytes, found) {
                return true;
            }
        } else if name_str.ends_with(".swift") {
            *found += 1;
            // Read up to max_bytes.
            if let Ok(mut file) = std::fs::File::open(&path) {
                use std::io::Read;
                let mut buf = vec![0u8; max_bytes];
                let n = file.read(&mut buf).unwrap_or(0);
                let slice = &buf[..n];
                if let Ok(text) = std::str::from_utf8(slice)
                    && text.contains("import SwiftUI")
                {
                    return true;
                }
            }
        }
    }
    false
}

// ---------------------------------------------------------------------------
// Main detection function
// ---------------------------------------------------------------------------

/// Detects the project kind(s) present at `root`.
///
/// Detection priority (first match wins for `primary`):
/// 1. `*.xcworkspace` dir → [`ProjectKind::XcodeWorkspace`]
/// 2. `*.xcodeproj` dir (root or depth ≤ 2) → [`ProjectKind::XcodeProject`]
/// 3. `Package.swift` → [`ProjectKind::SwiftPackage`]
/// 4. `angular.json` → [`ProjectKind::Angular`]
/// 5. `next.config.*` → [`ProjectKind::NextJs`]
/// 6. `package.json` → [`ProjectKind::NodeGeneric`]
/// 7. `Cargo.toml` → [`ProjectKind::Rust`]
/// 8. `pyproject.toml` or `requirements.txt` → [`ProjectKind::Python`]
/// 9. fallback → [`ProjectKind::PlainFolder`]
pub fn detect_project_kind(root: &Path) -> ProjectDetection {
    // Budget for total directory entries inspected (caps deep scans).
    let mut budget: usize = 2000;

    // Evaluate each marker.
    let xcworkspace = has_xcworkspace(root);
    let xcodeproj = has_xcodeproj(root, &mut budget);
    let swift_pkg = root.join("Package.swift").exists();
    let angular = root.join("angular.json").exists();
    let nextjs = root.join("next.config.js").exists()
        || root.join("next.config.ts").exists()
        || root.join("next.config.mjs").exists();
    let node = root.join("package.json").exists();
    let rust = root.join("Cargo.toml").exists();
    let python = root.join("pyproject.toml").exists() || root.join("requirements.txt").exists();

    // Build an ordered list of all matched kinds (priority order).
    let all_matched: &[(bool, ProjectKind)] = &[
        (xcworkspace, ProjectKind::XcodeWorkspace),
        (xcodeproj, ProjectKind::XcodeProject),
        (swift_pkg, ProjectKind::SwiftPackage),
        (angular, ProjectKind::Angular),
        (nextjs, ProjectKind::NextJs),
        (node, ProjectKind::NodeGeneric),
        (rust, ProjectKind::Rust),
        (python, ProjectKind::Python),
    ];

    let mut matched_kinds: Vec<&ProjectKind> = all_matched
        .iter()
        .filter(|(hit, _)| *hit)
        .map(|(_, k)| k)
        .collect();

    let primary = matched_kinds
        .first()
        .copied()
        .cloned()
        .unwrap_or(ProjectKind::PlainFolder);

    // Collect secondary kinds (everything that matched but isn't primary).
    let also: Vec<ProjectKind> = if matched_kinds.len() > 1 {
        matched_kinds.drain(1..).cloned().collect()
    } else {
        Vec::new()
    };

    // SwiftUI scan — only when primary is a Swift-based kind.
    let swiftui = if primary.is_swift() {
        scan_swiftui(root, 20, 4096)
    } else {
        false
    };

    ProjectDetection {
        primary,
        also,
        swiftui,
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp_subdir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(name);
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn detects_rust() {
        let dir = temp_subdir("ncode_test_rust_a1b2");
        fs::write(dir.join("Cargo.toml"), "[package]\nname = \"test\"").unwrap();
        let d = detect_project_kind(&dir);
        assert_eq!(d.primary, ProjectKind::Rust);
    }

    #[test]
    fn detects_node_generic() {
        let dir = temp_subdir("ncode_test_node_c3d4");
        fs::write(dir.join("package.json"), r#"{"name":"test"}"#).unwrap();
        let d = detect_project_kind(&dir);
        assert_eq!(d.primary, ProjectKind::NodeGeneric);
    }

    #[test]
    fn detects_swift_package() {
        let dir = temp_subdir("ncode_test_swiftpkg_e5f6");
        fs::write(dir.join("Package.swift"), "// swift-tools-version:5.9").unwrap();
        let d = detect_project_kind(&dir);
        assert_eq!(d.primary, ProjectKind::SwiftPackage);
    }

    #[test]
    fn detects_angular() {
        let dir = temp_subdir("ncode_test_angular_g7h8");
        fs::write(dir.join("angular.json"), "{}").unwrap();
        let d = detect_project_kind(&dir);
        assert_eq!(d.primary, ProjectKind::Angular);
    }

    #[test]
    fn swift_package_plus_rust_also() {
        let dir = temp_subdir("ncode_test_swiftrust_i9j0");
        fs::write(dir.join("Package.swift"), "// swift-tools-version:5.9").unwrap();
        fs::write(dir.join("Cargo.toml"), "[package]\nname = \"test\"").unwrap();
        let d = detect_project_kind(&dir);
        assert_eq!(d.primary, ProjectKind::SwiftPackage);
        assert!(
            d.also.contains(&ProjectKind::Rust),
            "also should contain Rust, got: {:?}",
            d.also
        );
    }

    #[test]
    fn empty_dir_is_plain_folder() {
        let dir = temp_subdir("ncode_test_empty_k1l2");
        let d = detect_project_kind(&dir);
        assert_eq!(d.primary, ProjectKind::PlainFolder);
    }

    #[test]
    fn nonexistent_path_is_plain_folder() {
        let dir = std::env::temp_dir().join("ncode_test_nonexistent_m3n4_xyzzy");
        // Make sure it truly does not exist.
        let _ = fs::remove_dir_all(&dir);
        let d = detect_project_kind(&dir);
        assert_eq!(d.primary, ProjectKind::PlainFolder);
    }
}
