//! Application state, messages, update logic, and view routing.

use crate::services::project_gen::{create_project_on_disk, NewProjectConfig};
use crate::services::{devices, dialogs, git, project_kind, swiftui, terminal};
use crate::templates::PlatformTab;
use crate::views::ide::workspace;
use crate::views::{clone_dialog, project_wizard, welcome};
use iced::widget::text_editor;
use iced::{clipboard, keyboard, mouse, window, Element, Event, Point, Size, Subscription, Task};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

static LAST_CURSOR_X: AtomicU32 = AtomicU32::new(0);
static LAST_CURSOR_Y: AtomicU32 = AtomicU32::new(0);
static IS_DRAGGING_SPLITTER: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Screen {
    Welcome,
    Clone,
    NewProjectWizard,
    Ide,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WizardStep {
    SelectTemplate,
    ConfigureOptions,
}

#[derive(Debug, Clone)]
pub struct WizardState {
    pub step: WizardStep,
    pub selected_platform: PlatformTab,
    pub template_filter: String,
    pub selected_template_id: &'static str,
    pub product_name: String,
    pub team: String,
    pub organization_id: String,
    pub interface: String,
    pub language: String,
    pub storage: String,
    pub host_in_cloudkit: bool,
    pub include_tests: bool,
}

impl Default for WizardState {
    fn default() -> Self {
        Self {
            step: WizardStep::SelectTemplate,
            selected_platform: PlatformTab::IOS,
            template_filter: String::new(),
            selected_template_id: "app",
            product_name: String::new(),
            team: "None".into(),
            organization_id: "com.example".into(),
            interface: "SwiftUI".into(),
            language: "Swift".into(),
            storage: "None".into(),
            host_in_cloudkit: false,
            include_tests: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct FileNode {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub is_xcodeproj: bool,
    pub is_xcassets: bool,
    pub is_expanded: bool,
    pub children: Vec<FileNode>,
}

impl FileNode {
    pub fn toggle_expanded(&mut self, target: &PathBuf) -> bool {
        if &self.path == target && self.is_dir {
            self.is_expanded = !self.is_expanded;
            return true;
        }
        for child in &mut self.children {
            if child.toggle_expanded(target) {
                return true;
            }
        }
        false
    }

    pub fn matches_filter(&self, query: &str) -> bool {
        if query.is_empty() {
            return true;
        }
        let q = query.to_lowercase();
        if self.name.to_lowercase().contains(&q) {
            return true;
        }
        self.children.iter().any(|c| c.matches_filter(query))
    }
}

fn scan_directory(dir: &std::path::Path, depth: usize) -> Vec<FileNode> {
    if depth > 6 {
        return Vec::new();
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };

    let mut nodes = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();

        // Skip noisy metadata/build directories
        if name == ".git" || name == ".DS_Store" || name == "target" || name == "xcuserdata" || name == ".build" {
            continue;
        }

        let is_dir = path.is_dir();
        let is_xcodeproj = is_dir && name.ends_with(".xcodeproj");
        let is_xcassets = is_dir && name.ends_with(".xcassets");

        let children = if is_dir && !is_xcassets {
            scan_directory(&path, depth + 1)
        } else {
            Vec::new()
        };

        nodes.push(FileNode {
            name,
            path,
            is_dir,
            is_xcodeproj,
            is_xcassets,
            is_expanded: depth < 1 && !is_xcodeproj,
            children,
        });
    }

    nodes.sort_by(|a, b| {
        match (a.is_dir, b.is_dir) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
        }
    });

    nodes
}

fn detect_git_branch(root: Option<&PathBuf>) -> Option<String> {
    if let Some(dir) = root {
        let head = dir.join(".git").join("HEAD");
        if let Ok(contents) = std::fs::read_to_string(head) {
            let trimmed = contents.trim();
            if let Some(branch) = trimmed.strip_prefix("ref: refs/heads/") {
                return Some(branch.to_string());
            }
            if !trimmed.is_empty() {
                return Some(trimmed.chars().take(7).collect());
            }
        }
    }
    None
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdeItem {
    ProjectRoot,
    AppSwift,
    ContentViewSwift,
    ItemSwift,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdeTab {
    General,
    Signing,
    ResourceTags,
    Info,
    BuildSettings,
    BuildPhases,
    BuildRules,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplitterKind {
    Sidebar,
    EditorCanvas,
}

fn should_show_canvas(file_name: &str, content: &str) -> bool {
    file_name.ends_with(".swift")
        && (content.contains("import SwiftUI")
            || content.contains("#Preview")
            || content.contains("PreviewProvider"))
}

#[derive(Debug, Clone)]
pub struct SearchMatch {
    pub path: PathBuf,
    pub rel_path: String,
    pub line_num: usize,
    pub line_preview: String,
}

#[derive(Debug, Clone)]
pub struct Bookmark {
    pub path: PathBuf,
    pub rel_path: String,
    pub line: usize,
    pub preview: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextAction {
    Cut,
    Copy,
    Paste,
    SelectAll,
    DuplicateLine,
    ToggleComment,
    ToggleBookmark,
    InsertSwiftUIView,
    InsertSwiftUIPreview,
    SaveFile,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuKind {
    App,
    File,
    Edit,
    View,
    Find,
    Navigate,
    Editor,
    Product,
    Debug,
    Integrate,
    Window,
    Help,
}

pub struct FileBuffer {
    pub content: text_editor::Content,
    pub is_dirty: bool,
    pub is_readonly: bool,
    pub readonly_reason: Option<String>,
    pub undo_stack: Vec<String>,
    pub redo_stack: Vec<String>,
    pub cached_is_swiftui: bool,
    pub cached_gutter_text: String,
    pub cached_line_count: usize,
}

fn build_gutter_text(line_count: usize) -> String {
    use std::fmt::Write;
    let total = line_count.max(1);
    let mut out = String::with_capacity(total * 5);
    for n in 1..=total {
        if n > 1 {
            out.push('\n');
        }
        let _ = write!(out, "{n:>4}");
    }
    out
}

impl FileBuffer {
    pub fn from_text(text: &str, file_name: &str) -> Self {
        let content = text_editor::Content::with_text(text);
        let line_count = content.line_count().max(1);
        let cached_gutter_text = build_gutter_text(line_count);
        let cached_is_swiftui = should_show_canvas(file_name, text);
        Self {
            content,
            is_dirty: false,
            is_readonly: false,
            readonly_reason: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            cached_is_swiftui,
            cached_gutter_text,
            cached_line_count: line_count,
        }
    }

    pub fn from_readonly(message: &str, reason: String) -> Self {
        let content = text_editor::Content::with_text(message);
        let line_count = content.line_count().max(1);
        Self {
            content,
            is_dirty: false,
            is_readonly: true,
            readonly_reason: Some(reason),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            cached_is_swiftui: false,
            cached_gutter_text: build_gutter_text(line_count),
            cached_line_count: line_count,
        }
    }

    pub fn refresh_gutter_cache(&mut self) {
        let lines = self.content.line_count().max(1);
        if lines != self.cached_line_count {
            self.cached_line_count = lines;
            self.cached_gutter_text = build_gutter_text(lines);
        }
    }

    pub fn push_undo_snapshot(&mut self) {
        let current = self.content.text();
        if self.undo_stack.last().is_some_and(|last| last == &current) {
            return;
        }
        self.undo_stack.push(current);
        if self.undo_stack.len() > 80 {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    pub fn undo(&mut self) -> bool {
        if let Some(prev) = self.undo_stack.pop() {
            let cur = self.content.text();
            self.redo_stack.push(cur);
            self.content = text_editor::Content::with_text(&prev);
            self.is_dirty = true;
            self.refresh_gutter_cache();
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self) -> bool {
        if let Some(next) = self.redo_stack.pop() {
            let cur = self.content.text();
            self.undo_stack.push(cur);
            self.content = text_editor::Content::with_text(&next);
            self.is_dirty = true;
            self.refresh_gutter_cache();
            true
        } else {
            false
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectScope {
    Project,
    Target,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectTab {
    Info,
    BuildSettings,
    PackageDependencies,
}

pub struct IdeState {
    pub project_name: String,
    pub project_path: Option<PathBuf>,
    pub selected_item: IdeItem,
    pub selected_path: Option<PathBuf>,
    pub show_project_settings: bool,
    pub project_scope: ProjectScope,
    pub project_tab: ProjectTab,
    pub settings_tab: IdeTab,
    pub build_settings_filter: String,
    pub build_settings_scope: usize,
    pub current_extension: String,
    pub current_file_name: String,
    pub has_item_swift: bool,
    pub editor_content: text_editor::Content,
    pub buffers: HashMap<PathBuf, FileBuffer>,
    pub file_tree: Vec<FileNode>,
    pub sidebar_filter: String,
    pub sidebar_visible: bool,
    pub canvas_visible: bool,
    pub canvas_user_hidden: bool,
    pub sidebar_width: f32,
    pub editor_ratio: f32,
    pub dragging_splitter: Option<SplitterKind>,
    pub window_size: Size,
    pub cursor_position: Point,
    pub context_menu: Option<Point>,
    pub active_navigator_tab: usize,
    pub source_control_tab: usize,
    pub reports_tab: usize,
    pub bookmarks: Vec<Bookmark>,
    pub git_branch: Option<String>,
    pub git_status_map: HashMap<PathBuf, char>,
    pub git_commits: Vec<terminal::GitCommit>,
    pub git_commit_msg: String,
    pub build_status: String,
    pub is_running: bool,
    pub open_tabs: Vec<PathBuf>,
    pub has_unsaved_changes: bool,
    pub last_error: Option<String>,
    pub pending_close_tab: Option<PathBuf>,
    pub pending_close_window: bool,
    pub search_query: String,
    pub replace_query: String,
    pub search_case_sensitive: bool,
    pub search_show_replace: bool,
    pub search_results: Vec<SearchMatch>,
    // In-file Find & Go-to-Line
    pub in_file_find_open: bool,
    pub in_file_find_query: String,
    pub in_file_replace_query: String,
    pub in_file_matches: Vec<(usize, usize)>,
    pub in_file_match_idx: usize,
    pub goto_line_open: bool,
    pub goto_line_input: String,
    // Open Quickly & Symbols
    pub open_quickly_open: bool,
    pub open_quickly_query: String,
    pub open_quickly_results: Vec<PathBuf>,
    pub active_symbols: Vec<(String, usize)>,
    // Integrated PowerShell Terminal & Issues
    pub terminal_visible: bool,
    pub terminal_tab: usize,
    pub terminal_maximized: bool,
    pub terminal_output: String,
    pub terminal_command: String,
    pub terminal_running: bool,
    pub running_pid: Arc<Mutex<Option<u32>>>,
    pub build_issues: Vec<terminal::BuildIssue>,
    // Real Xcode project.pbxproj settings
    pub pbx_settings: Option<terminal::PbxSettings>,
    // Detected project kind (populated on open).
    pub project_kind: Option<project_kind::ProjectDetection>,
    // IntelliJ/Android Studio-style expandable menu bar
    pub menu_bar_expanded: bool,
    pub open_menu: Option<MenuKind>,
    // Device selector & live SwiftUI preview
    pub selected_device_idx: usize,
    pub device_picker_open: bool,
    pub swiftui_preview: Option<swiftui::ir::ParseResult>,
    // Canvas appearance (dark/light mode) & interactive preview state
    pub canvas_dark_mode: bool,
    pub preview_state: swiftui::render::PreviewState,
}

impl IdeState {
    pub fn new(project_name: &str, project_path: Option<PathBuf>, has_swift_data: bool) -> Self {
        let initial_code = format!(
            "//\n// ContentView.swift\n// {}\n//\n// Created by Ncode on 28/4/24.\n//\n\nimport SwiftUI\n\nstruct ContentView: View {{\n    var body: some View {{\n        VStack {{\n            Image(systemName: \"globe\")\n                .imageScale(.large)\n                .foregroundStyle(.tint)\n            Text(\"Hello, world!\")\n        }}\n        .padding()\n    }}\n}}\n\n#Preview {{\n    ContentView()\n}}\n",
            project_name
        );

        let file_tree = project_path
            .as_ref()
            .map(|p| scan_directory(p, 0))
            .unwrap_or_default();
        let git_branch = detect_git_branch(project_path.as_ref());

        // Find ContentView.swift or first swift file on disk
        let default_file = project_path.as_ref().and_then(|p| {
            let direct = p.join(project_name).join("ContentView.swift");
            if direct.exists() {
                Some(direct)
            } else {
                find_first_code_file(&file_tree)
            }
        });

        let (loaded_code, selected_path, current_file_name, current_extension, open_tabs) =
            if let Some(ref fpath) = default_file {
                let code = std::fs::read_to_string(fpath).unwrap_or(initial_code);
                let fname = fpath
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| "ContentView.swift".into());
                let ext = fpath
                    .extension()
                    .map(|e| e.to_string_lossy().to_lowercase())
                    .unwrap_or_else(|| "swift".into());
                (code, Some(fpath.clone()), fname, ext, vec![fpath.clone()])
            } else {
                (
                    initial_code,
                    None,
                    "ContentView.swift".into(),
                    "swift".into(),
                    Vec::new(),
                )
            };

        let canvas_visible = should_show_canvas(&current_file_name, &loaded_code);
        let mut buffers = HashMap::new();
        if let Some(ref fpath) = selected_path {
            buffers.insert(fpath.clone(), FileBuffer::from_text(&loaded_code, &current_file_name));
        }
        let git_status_map = HashMap::new();
        let pbx_settings = project_path
            .as_deref()
            .and_then(|p| terminal::load_pbx_settings(p, project_name));

        let detected_kind = project_path
            .as_deref()
            .map(project_kind::detect_project_kind);
        let swiftui_preview = if canvas_visible || current_extension == "swift" {
            Some(swiftui::parser::parse(&loaded_code))
        } else {
            None
        };

        Self {
            project_name: project_name.to_string(),
            project_path,
            selected_item: IdeItem::ContentViewSwift,
            selected_path,
            show_project_settings: false,
            project_scope: ProjectScope::Target,
            project_tab: ProjectTab::Info,
            settings_tab: IdeTab::General,
            build_settings_filter: String::new(),
            build_settings_scope: 3, // Combined
            current_extension,
            current_file_name,
            has_item_swift: has_swift_data,
            editor_content: text_editor::Content::with_text(&loaded_code),
            buffers,
            file_tree,
            sidebar_filter: String::new(),
            sidebar_visible: true,
            canvas_visible,
            canvas_user_hidden: false,
            sidebar_width: 240.0,
            editor_ratio: 0.56,
            dragging_splitter: None,
            window_size: Size::new(960.0, 600.0),
            cursor_position: Point::ORIGIN,
            context_menu: None,
            active_navigator_tab: 0,
            source_control_tab: 0,
            reports_tab: 0,
            bookmarks: Vec::new(),
            git_branch,
            git_status_map,
            git_commits: Vec::new(),
            git_commit_msg: String::new(),
            build_status: "Ready".into(),
            is_running: false,
            open_tabs,
            has_unsaved_changes: false,
            last_error: None,
            pending_close_tab: None,
            pending_close_window: false,
            search_query: String::new(),
            replace_query: String::new(),
            search_case_sensitive: false,
            search_show_replace: false,
            search_results: Vec::new(),
            in_file_find_open: false,
            in_file_find_query: String::new(),
            in_file_replace_query: String::new(),
            in_file_matches: Vec::new(),
            in_file_match_idx: 0,
            goto_line_open: false,
            goto_line_input: String::new(),
            open_quickly_open: false,
            open_quickly_query: String::new(),
            open_quickly_results: Vec::new(),
            active_symbols: terminal::extract_symbols(&loaded_code, "swift"),
            terminal_visible: false,
            terminal_tab: 3, // Terminal
            terminal_maximized: false,
            terminal_output: String::from("PowerShell 7 / Windows PowerShell\n"),
            terminal_command: String::new(),
            terminal_running: false,
            running_pid: Arc::new(Mutex::new(None)),
            build_issues: Vec::new(),
            pbx_settings,
            project_kind: detected_kind,
            menu_bar_expanded: false,
            open_menu: None,
            selected_device_idx: devices::DEFAULT_PROFILE_IDX,
            device_picker_open: false,
            swiftui_preview,
            canvas_dark_mode: true,
            preview_state: swiftui::render::PreviewState::default(),
        }
    }

    pub fn active_content(&self) -> &text_editor::Content {
        if let Some(ref p) = self.selected_path
            && let Some(buf) = self.buffers.get(p)
        {
            return &buf.content;
        }
        &self.editor_content
    }

    pub fn active_content_mut(&mut self) -> &mut text_editor::Content {
        if let Some(ref p) = self.selected_path
            && let Some(buf) = self.buffers.get_mut(p)
        {
            return &mut buf.content;
        }
        &mut self.editor_content
    }

    pub fn active_gutter_text(&self) -> Option<&str> {
        if let Some(ref p) = self.selected_path
            && let Some(buf) = self.buffers.get(p)
        {
            return Some(&buf.cached_gutter_text);
        }
        None
    }

    pub fn active_readonly_reason(&self) -> Option<&str> {
        if let Some(ref p) = self.selected_path
            && let Some(buf) = self.buffers.get(p)
            && buf.is_readonly
        {
            return buf.readonly_reason.as_deref().or(Some("Read-only file"));
        }
        None
    }

    pub fn is_tab_dirty(&self, path: &PathBuf) -> bool {
        self.buffers.get(path).is_some_and(|b| b.is_dirty)
    }

    pub fn any_dirty(&self) -> bool {
        self.buffers.values().any(|b| b.is_dirty) || self.has_unsaved_changes
    }

    pub fn sync_dirty_flag(&mut self) {
        if let Some(ref p) = self.selected_path
            && let Some(buf) = self.buffers.get(p)
        {
            self.has_unsaved_changes = buf.is_dirty;
        }
    }

    pub fn open_file_path(&mut self, path: PathBuf) {
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n.to_string_lossy().ends_with(".xcodeproj")) {
                self.selected_item = IdeItem::ProjectRoot;
                self.selected_path = Some(path);
                self.show_project_settings = true;
            } else {
                self.toggle_folder(&path);
            }
            return;
        }

        self.show_project_settings = false;
        self.selected_path = Some(path.clone());
        self.current_file_name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "File".into());
        self.current_extension = path
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_else(|| "txt".into());

        if !self.open_tabs.contains(&path) {
            self.open_tabs.push(path.clone());
        }

        if let Some(existing) = self.buffers.get(&path) {
            if !self.canvas_user_hidden {
                self.canvas_visible = existing.cached_is_swiftui;
            }
            self.has_unsaved_changes = existing.is_dirty;
            let txt = existing.content.text();
            self.active_symbols = terminal::extract_symbols(&txt, &self.current_extension);
        } else {
            let buffer = load_buffer_from_disk(&path, &self.current_file_name);
            if !self.canvas_user_hidden {
                self.canvas_visible = !buffer.is_readonly && buffer.cached_is_swiftui;
            }
            self.has_unsaved_changes = buffer.is_dirty;
            let txt = buffer.content.text();
            self.active_symbols = terminal::extract_symbols(&txt, &self.current_extension);
            self.buffers.insert(path, buffer);
        }
        self.context_menu = None;
        if self.in_file_find_open {
            self.recompute_in_file_matches();
        }
        self.refresh_swiftui_preview();
    }

    pub fn refresh_swiftui_preview(&mut self) {
        if self.canvas_visible || self.current_extension == "swift" {
            let code = self.active_content().text();
            self.swiftui_preview = Some(swiftui::parser::parse(&code));
        } else {
            self.swiftui_preview = None;
        }
    }

    pub fn toggle_bookmark_at_cursor(&mut self) {
        let Some(ref path) = self.selected_path else {
            return;
        };
        let line_1 = self.active_content().cursor().position.line + 1;
        if let Some(pos) = self.bookmarks.iter().position(|b| &b.path == path && b.line == line_1) {
            self.bookmarks.remove(pos);
            return;
        }
        let rel_path = self
            .project_path
            .as_ref()
            .and_then(|root| path.strip_prefix(root).ok())
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| self.current_file_name.clone());
        let text = self.active_content().text();
        let preview = text
            .lines()
            .nth(line_1.saturating_sub(1))
            .unwrap_or("")
            .trim()
            .chars()
            .take(55)
            .collect();
        self.bookmarks.push(Bookmark {
            path: path.clone(),
            rel_path,
            line: line_1,
            preview,
        });
    }

    pub fn recompute_open_quickly(&mut self) {
        self.open_quickly_results.clear();
        let mut all_files = Vec::new();
        collect_searchable_files(&self.file_tree, &mut all_files);
        let q = self.open_quickly_query.trim().to_lowercase();
        for f in all_files {
            let name = f
                .file_name()
                .map(|n| n.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            if q.is_empty() || name.contains(&q) || f.to_string_lossy().to_lowercase().contains(&q) {
                self.open_quickly_results.push(f);
                if self.open_quickly_results.len() >= 20 {
                    break;
                }
            }
        }
    }

    pub fn run_workspace_search(&mut self) {
        self.search_results.clear();
        let query = self.search_query.trim();
        if query.is_empty() {
            return;
        }
        let Some(ref root) = self.project_path else {
            return;
        };

        let mut files = Vec::new();
        collect_searchable_files(&self.file_tree, &mut files);

        let q_lower = query.to_lowercase();
        for fpath in files {
            let Ok(content) = std::fs::read_to_string(&fpath) else {
                continue;
            };
            let rel = fpath
                .strip_prefix(root)
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|_| fpath.to_string_lossy().to_string());

            for (idx, line) in content.lines().enumerate() {
                let matched = if self.search_case_sensitive {
                    line.contains(query)
                } else {
                    line.to_lowercase().contains(&q_lower)
                };
                if matched {
                    self.search_results.push(SearchMatch {
                        path: fpath.clone(),
                        rel_path: rel.clone(),
                        line_num: idx + 1,
                        line_preview: line.trim().chars().take(60).collect(),
                    });
                    if self.search_results.len() >= 150 {
                        return;
                    }
                }
            }
        }
    }

    pub fn replace_all_in_workspace(&mut self) {
        let query = self.search_query.clone();
        if query.is_empty() {
            return;
        }
        let replacement = self.replace_query.clone();
        let mut files = Vec::new();
        collect_searchable_files(&self.file_tree, &mut files);

        let mut modified_count = 0usize;
        for fpath in files {
            let Ok(content) = std::fs::read_to_string(&fpath) else {
                continue;
            };
            let updated = if self.search_case_sensitive {
                if !content.contains(&query) {
                    continue;
                }
                content.replace(&query, &replacement)
            } else {
                replace_case_insensitive(&content, &query, &replacement)
            };

            if updated != content && std::fs::write(&fpath, &updated).is_ok() {
                modified_count += 1;
                if let Some(buf) = self.buffers.get_mut(&fpath) {
                    buf.content = text_editor::Content::with_text(&updated);
                    buf.is_dirty = false;
                }
                if self.selected_path.as_ref() == Some(&fpath) {
                    self.has_unsaved_changes = false;
                }
            }
        }

        if modified_count > 0 {
            self.build_status = format!("Replaced in {modified_count} file(s)");
        }
        self.run_workspace_search();
    }

    pub fn toggle_folder(&mut self, path: &PathBuf) {
        for node in &mut self.file_tree {
            if node.toggle_expanded(path) {
                break;
            }
        }
    }

    pub fn save_current_file(&mut self) {
        let Some(ref path) = self.selected_path else {
            return;
        };
        if !path.is_file() {
            return;
        }
        if let Some(reason) = self.active_readonly_reason() {
            self.last_error = Some(format!("Cannot save: {reason}"));
            return;
        }

        let text = self.active_content().text();
        match std::fs::write(path, text) {
            Ok(()) => {
                if let Some(buf) = self.buffers.get_mut(path) {
                    buf.is_dirty = false;
                }
                self.has_unsaved_changes = false;
                self.last_error = None;
                self.build_status = "Saved".into();
                if let Some(ref root) = self.project_path {
                    self.git_status_map = terminal::read_git_status(root);
                }
            }
            Err(err) => {
                self.last_error = Some(format!("Failed to save {}: {err}", path.display()));
            }
        }
    }

    pub fn refresh_tree(&mut self) {
        if let Some(ref path) = self.project_path {
            self.file_tree = scan_directory(path, 0);
            self.git_status_map = terminal::read_git_status(path);
        }
    }

    pub fn recompute_in_file_matches(&mut self) {
        self.in_file_matches.clear();
        self.in_file_match_idx = 0;
        let q = self.in_file_find_query.trim();
        if q.is_empty() {
            return;
        }
        let q_lower = q.to_lowercase();
        let text = self.active_content().text();
        for (line_idx, line) in text.lines().enumerate() {
            let line_lower = line.to_lowercase();
            let mut offset = 0;
            while let Some(pos) = line_lower[offset..].find(&q_lower) {
                let col_chars = line[..offset + pos].chars().count();
                self.in_file_matches.push((line_idx, col_chars));
                offset += pos + q_lower.len().max(1);
            }
        }
    }

    pub fn jump_to_line(&mut self, line_1_based: usize) {
        let target_line = line_1_based.saturating_sub(1);
        let content = self.active_content_mut();
        let max_line = content.line_count().saturating_sub(1);
        let clamped = target_line.min(max_line);
        content.perform(text_editor::Action::Move(text_editor::Motion::DocumentStart));
        for _ in 0..clamped {
            content.perform(text_editor::Action::Move(text_editor::Motion::Down));
        }
    }

    pub fn toggle_comment_current(&mut self) {
        let ext = self.current_extension.clone();
        let prefix = comment_prefix_for_ext(&ext);
        let prefix_sp = format!("{prefix} ");

        let content = self.active_content_mut();
        let full_text = content.text();
        let mut lines: Vec<String> = full_text.lines().map(String::from).collect();
        if lines.is_empty() {
            return;
        }

        let cursor = content.cursor();
        let cur_line = cursor.position.line.min(lines.len() - 1);
        let (start_line, end_line) = if let Some(sel) = cursor.selection {
            let a = sel.line.min(cur_line).min(lines.len() - 1);
            let b = sel.line.max(cur_line).min(lines.len() - 1);
            (a, b)
        } else {
            (cur_line, cur_line)
        };

        let all_commented = (start_line..=end_line).all(|i| {
            let t = lines[i].trim_start();
            t.is_empty() || t.starts_with(prefix)
        });

        for line in lines.iter_mut().take(end_line + 1).skip(start_line) {
            let trimmed = line.trim_start();
            if trimmed.is_empty() {
                continue;
            }
            let indent_len = line.len() - trimmed.len();
            let indent = line[..indent_len].to_string();
            if all_commented {
                if let Some(rest) = trimmed.strip_prefix(&prefix_sp) {
                    *line = format!("{indent}{rest}");
                } else if let Some(rest) = trimmed.strip_prefix(prefix) {
                    *line = format!("{indent}{rest}");
                }
            } else {
                *line = format!("{indent}{prefix_sp}{trimmed}");
            }
        }

        let new_text = lines.join("\n") + if full_text.ends_with('\n') { "\n" } else { "" };
        if let Some(ref p) = self.selected_path
            && let Some(buf) = self.buffers.get_mut(p)
        {
            buf.push_undo_snapshot();
            buf.content = text_editor::Content::with_text(&new_text);
            buf.is_dirty = true;
        } else {
            self.editor_content = text_editor::Content::with_text(&new_text);
        }
        self.has_unsaved_changes = true;
    }

    pub fn duplicate_selection_or_line(&mut self) {
        if let Some(sel) = self.active_content().selection() {
            let content = self.active_content_mut();
            content.perform(text_editor::Action::Move(text_editor::Motion::Right));
            content.perform(text_editor::Action::Edit(text_editor::Edit::Paste(Arc::new(sel))));
            self.has_unsaved_changes = true;
            if let Some(ref p) = self.selected_path
                && let Some(buf) = self.buffers.get_mut(p)
            {
                buf.is_dirty = true;
            }
            return;
        }

        let line_idx = self.active_content().cursor().position.line;
        let text = self.active_content().text();
        if let Some(line_str) = text.lines().nth(line_idx) {
            let dup = format!("\n{line_str}");
            let content = self.active_content_mut();
            content.perform(text_editor::Action::Move(text_editor::Motion::End));
            content.perform(text_editor::Action::Edit(text_editor::Edit::Paste(Arc::new(dup))));
            self.has_unsaved_changes = true;
            if let Some(ref p) = self.selected_path
                && let Some(buf) = self.buffers.get_mut(p)
            {
                buf.is_dirty = true;
            }
        }
    }

    pub fn handle_auto_indent_enter(&mut self) {
        let line_idx = self.active_content().cursor().position.line;
        let text = self.active_content().text();
        let line = text.lines().nth(line_idx).unwrap_or("");
        let indent_len = line.len() - line.trim_start().len();
        let mut indent = line[..indent_len].to_string();
        let trimmed_end = line.trim_end();
        if trimmed_end.ends_with('{') || trimmed_end.ends_with(':') || trimmed_end.ends_with('(') {
            indent.push_str("    ");
        }
        let insert = format!("\n{indent}");
        if let Some(ref p) = self.selected_path
            && let Some(buf) = self.buffers.get_mut(p)
        {
            buf.push_undo_snapshot();
            buf.content.perform(text_editor::Action::Edit(text_editor::Edit::Paste(Arc::new(insert))));
            buf.is_dirty = true;
        } else {
            self.editor_content.perform(text_editor::Action::Edit(text_editor::Edit::Paste(Arc::new(insert))));
        }
        self.has_unsaved_changes = true;
    }

    pub fn handle_tab_indent(&mut self, shift: bool) {
        if !shift {
            let spaces = "    ".to_string();
            if let Some(ref p) = self.selected_path
                && let Some(buf) = self.buffers.get_mut(p)
            {
                buf.push_undo_snapshot();
                buf.content.perform(text_editor::Action::Edit(text_editor::Edit::Paste(Arc::new(spaces))));
                buf.is_dirty = true;
            } else {
                self.editor_content.perform(text_editor::Action::Edit(text_editor::Edit::Paste(Arc::new(spaces))));
            }
            self.has_unsaved_changes = true;
        } else {
            let line_idx = self.active_content().cursor().position.line;
            let full_text = self.active_content().text();
            let mut lines: Vec<String> = full_text.lines().map(String::from).collect();
            if let Some(line) = lines.get_mut(line_idx) {
                let mut removed = 0;
                while removed < 4 && line.starts_with(' ') {
                    line.remove(0);
                    removed += 1;
                }
                if removed == 0 && line.starts_with('\t') {
                    line.remove(0);
                }
                let new_text = lines.join("\n") + if full_text.ends_with('\n') { "\n" } else { "" };
                if let Some(ref p) = self.selected_path
                    && let Some(buf) = self.buffers.get_mut(p)
                {
                    buf.push_undo_snapshot();
                    buf.content = text_editor::Content::with_text(&new_text);
                    buf.is_dirty = true;
                } else {
                    self.editor_content = text_editor::Content::with_text(&new_text);
                }
                self.has_unsaved_changes = true;
            }
        }
    }

    pub fn load_file(&mut self, item: IdeItem) {
        self.selected_item = item;
        if item == IdeItem::ProjectRoot {
            self.show_project_settings = true;
            self.selected_path = self.project_path.clone();
            return;
        }
        self.show_project_settings = false;
        let file_subpath = match item {
            IdeItem::ProjectRoot => return,
            IdeItem::AppSwift => format!("{}/{}App.swift", self.project_name, self.project_name),
            IdeItem::ContentViewSwift => format!("{}/ContentView.swift", self.project_name),
            IdeItem::ItemSwift => format!("{}/Item.swift", self.project_name),
        };

        self.current_extension = "swift".into();
        self.current_file_name = match item {
            IdeItem::AppSwift => format!("{}App.swift", self.project_name),
            IdeItem::ContentViewSwift => "ContentView.swift".into(),
            IdeItem::ItemSwift => "Item.swift".into(),
            IdeItem::ProjectRoot => String::new(),
        };

        if let Some(ref root) = self.project_path {
            let full_path = root.join(&file_subpath);
            if full_path.exists() {
                self.open_file_path(full_path);
                return;
            }
        }

        // Fallback default code
        let fallback = match item {
            IdeItem::AppSwift => format!("//\n// {}App.swift\n//\n\nimport SwiftUI\n\n@main\nstruct {}App: App {{\n    var body: some Scene {{\n        WindowGroup {{\n            ContentView()\n        }}\n    }}\n}}\n", self.project_name, self.project_name),
            IdeItem::ContentViewSwift => "//\n// ContentView.swift\n//\n\nimport SwiftUI\n\nstruct ContentView: View {\n    var body: some View {\n        Text(\"Hello, world!\")\n    }\n}\n".to_string(),
            IdeItem::ItemSwift => "//\n// Item.swift\n//\n\nimport Foundation\nimport SwiftData\n\n@Model\nfinal class Item {\n    var timestamp: Date\n    init(timestamp: Date) {\n        self.timestamp = timestamp\n    }\n}\n".to_string(),
            IdeItem::ProjectRoot => String::new(),
        };
        if !self.canvas_user_hidden {
            self.canvas_visible = should_show_canvas(&self.current_file_name, &fallback);
        }
        self.editor_content = text_editor::Content::with_text(&fallback);
        self.has_unsaved_changes = false;
        self.refresh_swiftui_preview();
    }
}

fn load_buffer_from_disk(path: &std::path::Path, file_name: &str) -> FileBuffer {
    const MAX_EDITABLE_BYTES: u64 = 2 * 1024 * 1024; // 2 MB
    if let Ok(meta) = std::fs::metadata(path)
        && meta.len() > MAX_EDITABLE_BYTES
    {
        return FileBuffer::from_readonly(
            "// File too large (>2 MB) — opened in read-only mode.",
            "Large file (>2 MB) is read-only".into(),
        );
    }

    match std::fs::read(path) {
        Ok(bytes) => {
            if bytes.contains(&0) {
                return FileBuffer::from_readonly(
                    "// Binary file — editing disabled to protect file integrity.",
                    "Binary file is read-only".into(),
                );
            }
            match String::from_utf8(bytes) {
                Ok(text) => FileBuffer::from_text(&text, file_name),
                Err(_) => FileBuffer::from_readonly(
                    "// Non-UTF-8 file — opened in read-only mode.",
                    "Non-UTF-8 file is read-only".into(),
                ),
            }
        }
        Err(err) => FileBuffer::from_readonly(
            &format!("// Could not read file: {err}"),
            format!("Unreadable file: {err}"),
        ),
    }
}

fn comment_prefix_for_ext(ext: &str) -> &'static str {
    match ext {
        "py" | "yml" | "yaml" | "toml" | "sh" | "bash" | "zsh" | "gitignore" | "rb" => "#",
        "sql" | "lua" => "--",
        _ => "//",
    }
}

fn collect_searchable_files(nodes: &[FileNode], out: &mut Vec<PathBuf>) {
    for node in nodes {
        if node.is_dir {
            if !node.is_xcodeproj && !node.is_xcassets {
                collect_searchable_files(&node.children, out);
            }
        } else {
            out.push(node.path.clone());
        }
    }
}

fn replace_case_insensitive(haystack: &str, needle: &str, replacement: &str) -> String {
    if needle.is_empty() {
        return haystack.to_string();
    }
    let lower_hay = haystack.to_lowercase();
    let lower_needle = needle.to_lowercase();
    let mut result = String::with_capacity(haystack.len());
    let mut last_end = 0;

    for (start, _) in lower_hay.match_indices(&lower_needle) {
        if start < last_end {
            continue;
        }
        if haystack.is_char_boundary(start) && haystack.is_char_boundary(start + needle.len()) {
            result.push_str(&haystack[last_end..start]);
            result.push_str(replacement);
            last_end = start + needle.len();
        }
    }
    result.push_str(&haystack[last_end..]);
    result
}

fn find_first_code_file(nodes: &[FileNode]) -> Option<PathBuf> {
    for node in nodes {
        if !node.is_dir && (node.name.ends_with(".swift") || node.name.ends_with(".rs") || node.name.ends_with(".md")) {
            return Some(node.path.clone());
        }
        if node.is_dir && !node.is_xcodeproj && !node.is_xcassets
            && let Some(found) = find_first_code_file(&node.children)
        {
            return Some(found);
        }
    }
    None
}

#[derive(Debug, Clone)]
pub enum RightPanelMode {
    Empty,
    OpenPicker,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecentKind {
    Folder,
    File,
}

#[derive(Debug, Clone)]
pub struct RecentEntry {
    pub name: String,
    pub path: PathBuf,
    pub kind: RecentKind,
}

#[derive(Debug, Clone)]
pub enum CloneStatus {
    Idle,
    Verifying { repo_name: String, phase: f32 },
    PickingFolder,
    Cloning { repo_name: String, percent: f32, stage: String },
    Completed,
    Failed(String),
}

pub struct CloneFormState {
    pub url: String,
    pub parent_dir: PathBuf,
    pub folder_name: String,
    pub custom_folder_name: bool,
    pub status: CloneStatus,
    pub cancel_flag: Option<Arc<AtomicBool>>,
    pub github_username: String,
    pub github_input: String,
    pub show_github_connect: bool,
    pub github_repos: Vec<git::GitHubRepo>,
    pub github_loading: bool,
    pub github_error: Option<String>,
    pub selected_repo_idx: Option<usize>,
}

impl CloneFormState {
    pub fn new() -> Self {
        Self {
            url: String::new(),
            parent_dir: git::default_clone_parent(),
            folder_name: String::new(),
            custom_folder_name: false,
            status: CloneStatus::Idle,
            cancel_flag: None,
            github_username: String::new(),
            github_input: String::new(),
            show_github_connect: false,
            github_repos: Vec::new(),
            github_loading: false,
            github_error: None,
            selected_repo_idx: None,
        }
    }

    pub fn is_valid(&self) -> bool {
        let u = self.url.trim();
        !u.is_empty() && (u.contains("://") || u.starts_with("git@")) && !self.folder_name.trim().is_empty()
    }
}

pub struct State {
    pub screen: Screen,
    pub show_on_launch: bool,
    pub right_panel: RightPanelMode,
    pub recent_entries: Vec<RecentEntry>,
    pub clone_form: CloneFormState,
    pub wizard: WizardState,
    pub ide: IdeState,
    pub swift_status: Option<crate::services::swift_env::SwiftStatus>,
    pub swift_modal_dismissed: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            screen: Screen::Welcome,
            show_on_launch: true,
            right_panel: RightPanelMode::Empty,
            recent_entries: Vec::new(),
            clone_form: CloneFormState::new(),
            wizard: WizardState::default(),
            ide: IdeState::new("CursoiOS", None, false),
            swift_status: None,
            swift_modal_dismissed: false,
        }
    }
}

/// Boot function: initialises state and launches the Swift environment check in the background.
pub fn boot() -> (State, Task<Message>) {
    let state = State::default();
    let task = Task::perform(
        async { crate::services::swift_env::check_swift() },
        Message::SwiftCheckFinished,
    );
    (state, task)
}

#[derive(Debug, Clone)]
pub enum Message {
    // Window controls
    DragWindow,
    MinimizeWindow,
    MaximizeWindow,
    CloseWindow,

    // Welcome actions
    CreateNewProject,
    ShowOpenOptions,
    ToggleShowOnLaunch(bool),
    DismissRightPanel,
    ClearRecent,
    SelectRecent(usize),

    // Open file / folder dialogs
    PickOpenFolder,
    PickOpenFile,
    OpenFolderPicked(Option<PathBuf>),
    OpenFilePicked(Option<PathBuf>),

    // Clone flow
    OpenCloneView,
    BackToWelcome,
    CloneUrlChanged(String),
    CloneDestinationPicked(Option<PathBuf>),
    StartClone,
    CloneVerifyTick,
    CloneVerifyFolderPicked(Option<PathBuf>),
    CancelClone,
    CloneStreamEvent(git::CloneEvent),
    CloneToggleGitHubConnect,
    CloneGitHubUsernameChanged(String),
    CloneFetchGitHubRepos,
    CloneGitHubReposFetched(Result<Vec<git::GitHubRepo>, String>),
    CloneSelectRepo(usize),

    // Project creation wizard flow
    WizardPlatformTab(PlatformTab),
    WizardFilterChanged(String),
    WizardSelectTemplate(&'static str),
    WizardNext,
    WizardPrevious,
    WizardCancel,
    WizardProductNameChanged(String),
    WizardTeamChanged(String),
    WizardOrgIdChanged(String),
    WizardInterfaceChanged(String),
    WizardLanguageChanged(String),
    WizardStorageChanged(String),
    WizardToggleCloudKit(bool),
    WizardToggleTests(bool),
    WizardFinish,
    WizardCreatedFolder(Option<PathBuf>),

    // IDE flow
    IdeBackToWelcome,
    IdeToggleSidebar,
    IdeToggleCanvas,
    IdeStartDragSplitter(SplitterKind),
    EventOccurred(Event),
    IdeNavigatorTab(usize),
    IdeFilterChanged(String),
    IdeToggleFolder(PathBuf),
    IdeSelectFile(PathBuf),
    IdeSelectProjectRoot,
    IdeCloseTab(PathBuf),
    IdeSaveCurrentFile,
    IdeRefreshTree,
    IdeSearchQueryChanged(String),
    IdeReplaceQueryChanged(String),
    IdeToggleCaseSensitive,
    IdeToggleShowReplace,
    IdeReplaceAll,
    IdeOpenContextMenu,
    IdeDismissContextMenu,
    IdeContextAction(ContextAction),
    IdeClipboardPaste(Option<String>),
    IdeDismissError,
    IdeConfirmDiscardTab,
    IdeCancelDiscardTab,
    IdeConfirmCloseWindow,
    IdeCancelCloseWindow,
    // In-file Find & Go-to-Line
    IdeToggleInFileFind,
    IdeInFileFindChanged(String),
    IdeInFileReplaceChanged(String),
    IdeInFileFindNext,
    IdeInFileFindPrev,
    IdeInFileReplaceOne,
    IdeInFileReplaceAll,
    IdeToggleGotoLine,
    IdeGotoLineChanged(String),
    IdeGotoLineSubmit,
    // Open Quickly & Symbols
    IdeToggleOpenQuickly,
    IdeOpenQuicklyChanged(String),
    IdeOpenQuicklySubmit,
    IdeProjectScope(ProjectScope),
    IdeProjectTab(ProjectTab),
    IdeBuildSettingsFilterChanged(String),
    IdeBuildSettingsScope(usize),
    IdeJumpToIssue(PathBuf, usize),
    // Integrated Terminal
    IdeToggleTerminal,
    IdeTerminalTab(usize),
    IdeToggleTerminalMaximize,
    IdeTerminalCommandChanged(String),
    IdeTerminalRunCommand,
    IdeTerminalClear,
    IdeTerminalStreamEvent(terminal::TerminalEvent),
    // Git Source Control & Bookmarks & Reports
    IdeSourceControlTab(usize),
    IdeReportsTab(usize),
    IdeToggleBookmark,
    IdeRemoveBookmark(usize),
    IdeGitStatusLoaded(HashMap<PathBuf, char>),
    IdeGitInit,
    IdeGitCommitMsgChanged(String),
    IdeGitStageAndCommit,
    IdeGitPush,
    // Real Xcode project.pbxproj Settings
    IdePbxBundleIdChanged(String),
    IdePbxDeploymentTargetChanged(String),
    IdePbxVersionChanged(String),
    IdePbxBuildChanged(String),
    IdePbxSave,
    IdeSelectItem(IdeItem),
    IdeSettingsTab(IdeTab),
    IdeEditorAction(text_editor::Action),
    IdeRunProject,
    IdeStopProject,
    // Swift environment
    SwiftCheckFinished(crate::services::swift_env::SwiftStatus),
    SwiftInstallDismissed,
    SwiftInstallOpenWebsite,
    // Expandable top menu bar
    IdeToggleMenuBar,
    IdeOpenMenu(MenuKind),
    IdeHoverMenu(MenuKind),
    IdeCloseMenu,
    IdeMenuPick(Box<Message>),
    // Device picker & edit undo/redo
    IdeToggleDevicePicker,
    IdeSelectDevice(usize),
    IdeCloseDevicePicker,
    IdeUndo,
    IdeRedo,
    IdeToggleCanvasAppearance,
    // Interactive SwiftUI preview controls
    IdePreviewToggle(String, bool),
    IdePreviewTextChanged(String, String),
    IdePreviewButtonTap(String),
}

pub fn update(state: &mut State, message: Message) -> Task<Message> {
    match message {
        Message::DragWindow => {
            return window::oldest().and_then(window::drag);
        }
        Message::MinimizeWindow => {
            return window::oldest().and_then(|id| window::minimize(id, true));
        }
        Message::MaximizeWindow => {
            return window::oldest().and_then(window::toggle_maximize);
        }
        Message::CloseWindow => {
            if state.screen == Screen::Ide && state.ide.any_dirty() && !state.ide.pending_close_window {
                state.ide.pending_close_window = true;
                return Task::none();
            }
            if let Some(flag) = &state.clone_form.cancel_flag {
                flag.store(true, Ordering::Relaxed);
            }
            return iced::exit();
        }
        Message::CreateNewProject => {
            state.wizard = WizardState::default();
            state.screen = Screen::NewProjectWizard;
        }
        Message::ShowOpenOptions => {
            state.right_panel = RightPanelMode::OpenPicker;
        }
        Message::ToggleShowOnLaunch(checked) => {
            state.show_on_launch = checked;
        }
        Message::DismissRightPanel => {
            state.right_panel = RightPanelMode::Empty;
        }
        Message::ClearRecent => {
            state.recent_entries.clear();
        }
        Message::SelectRecent(index) => {
            if let Some(entry) = state.recent_entries.get(index) {
                let has_swift_data = entry.path.join(&entry.name).join("Item.swift").exists();
                state.ide = IdeState::new(&entry.name, Some(entry.path.clone()), has_swift_data);
                state.screen = Screen::Ide;
            }
        }
        Message::PickOpenFolder => {
            let start = state.recent_entries.first().map(|e| e.path.clone());
            return Task::perform(dialogs::pick_folder(start), Message::OpenFolderPicked);
        }
        Message::PickOpenFile => {
            let start = state
                .recent_entries
                .first()
                .and_then(|e| e.path.parent().map(PathBuf::from));
            return Task::perform(dialogs::pick_file(start), Message::OpenFilePicked);
        }
        Message::OpenFolderPicked(Some(path)) => {
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "Project".into());
            let has_swift_data = path.join(&name).join("Item.swift").exists();
            state.ide = IdeState::new(&name, Some(path.clone()), has_swift_data);
            push_recent(state, path, RecentKind::Folder);
            state.screen = Screen::Ide;
        }
        Message::OpenFilePicked(Some(path)) => {
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "File".into());
            let parent = path.parent().map(PathBuf::from);
            state.ide = IdeState::new(&name, parent, false);
            state.ide.open_file_path(path.clone());
            push_recent(state, path, RecentKind::File);
            state.screen = Screen::Ide;
        }
        Message::OpenFolderPicked(None) | Message::OpenFilePicked(None) => {}
        Message::OpenCloneView => {
            state.clone_form.status = CloneStatus::Idle;
            state.screen = Screen::Clone;
        }
        Message::BackToWelcome => {
            if let Some(flag) = &state.clone_form.cancel_flag {
                flag.store(true, Ordering::Relaxed);
            }
            state.clone_form.cancel_flag = None;
            state.clone_form.status = CloneStatus::Idle;
            state.screen = Screen::Welcome;
        }
        Message::CloneUrlChanged(url) => {
            state.clone_form.selected_repo_idx = None;
            if !state.clone_form.custom_folder_name {
                state.clone_form.folder_name =
                    git::repo_name_from_url(&url).unwrap_or_default();
            }
            state.clone_form.url = url;
        }
        Message::CloneDestinationPicked(Some(path)) => {
            state.clone_form.parent_dir = path;
        }
        Message::CloneDestinationPicked(None) => {}
        Message::CloneToggleGitHubConnect => {
            state.clone_form.show_github_connect = !state.clone_form.show_github_connect;
        }
        Message::CloneGitHubUsernameChanged(name) => {
            state.clone_form.github_input = name;
        }
        Message::CloneFetchGitHubRepos => {
            let user = state.clone_form.github_input.trim().to_string();
            if user.is_empty() {
                state.clone_form.github_error = Some("Enter a GitHub username.".into());
                return Task::none();
            }
            state.clone_form.github_username = user.clone();
            state.clone_form.github_loading = true;
            state.clone_form.github_error = None;
            return Task::perform(git::fetch_github_repos(user), Message::CloneGitHubReposFetched);
        }
        Message::CloneGitHubReposFetched(Ok(repos)) => {
            state.clone_form.github_loading = false;
            state.clone_form.github_error = None;
            state.clone_form.show_github_connect = false;
            state.clone_form.github_repos = repos;
        }
        Message::CloneGitHubReposFetched(Err(err)) => {
            state.clone_form.github_loading = false;
            state.clone_form.github_error = Some(err);
        }
        Message::CloneSelectRepo(idx) => {
            if let Some(repo) = state.clone_form.github_repos.get(idx) {
                state.clone_form.selected_repo_idx = Some(idx);
                state.clone_form.url = repo.clone_url.clone();
                state.clone_form.folder_name = repo.name.clone();
                state.clone_form.custom_folder_name = false;
            }
        }
        Message::StartClone => {
            if !state.clone_form.is_valid() {
                return Task::none();
            }
            let repo_name = if !state.clone_form.folder_name.trim().is_empty() {
                state.clone_form.folder_name.trim().to_string()
            } else {
                git::repo_name_from_url(&state.clone_form.url)
                    .unwrap_or_else(|| "Repository".into())
            };
            state.clone_form.status = CloneStatus::Verifying {
                repo_name,
                phase: 0.0,
            };
        }
        Message::CloneVerifyTick => {
            let should_open_picker = if let CloneStatus::Verifying { phase, .. } = &mut state.clone_form.status {
                *phase += 1.6;
                *phase >= 100.0
            } else {
                false
            };

            if should_open_picker {
                state.clone_form.status = CloneStatus::PickingFolder;
                let start = Some(state.clone_form.parent_dir.clone());
                return Task::perform(dialogs::pick_folder(start), Message::CloneVerifyFolderPicked);
            }
        }
        Message::CloneVerifyFolderPicked(Some(folder)) => {
            state.clone_form.parent_dir = folder;
            let repo_name = if !state.clone_form.folder_name.trim().is_empty() {
                state.clone_form.folder_name.trim().to_string()
            } else {
                git::repo_name_from_url(&state.clone_form.url)
                    .unwrap_or_else(|| "Repository".into())
            };

            let cancel_flag = Arc::new(AtomicBool::new(false));
            state.clone_form.cancel_flag = Some(Arc::clone(&cancel_flag));
            state.clone_form.status = CloneStatus::Cloning {
                repo_name,
                percent: 5.0,
                stage: "Counting objects...".into(),
            };

            let stream = git::clone_repository(
                state.clone_form.url.clone(),
                state.clone_form.parent_dir.clone(),
                state.clone_form.folder_name.clone(),
                cancel_flag,
            );
            return Task::run(stream, Message::CloneStreamEvent);
        }
        Message::CloneVerifyFolderPicked(None) => {
            state.clone_form.status = CloneStatus::Idle;
        }
        Message::CancelClone => {
            if let Some(flag) = &state.clone_form.cancel_flag {
                flag.store(true, Ordering::Relaxed);
            }
            state.clone_form.cancel_flag = None;
            state.clone_form.status = CloneStatus::Idle;
        }
        Message::CloneStreamEvent(event) => match event {
            git::CloneEvent::Progress { percent, stage } => {
                let repo_name = match &state.clone_form.status {
                    CloneStatus::Cloning { repo_name, .. } => repo_name.clone(),
                    _ => state.clone_form.folder_name.clone(),
                };
                state.clone_form.status = CloneStatus::Cloning {
                    repo_name,
                    percent,
                    stage,
                };
            }
            git::CloneEvent::Finished(path) => {
                state.clone_form.cancel_flag = None;
                state.clone_form.status = CloneStatus::Completed;
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| "Repository".into());
                let has_swift_data = path.join(&name).join("Item.swift").exists();
                push_recent(state, path.clone(), RecentKind::Folder);
                state.ide = IdeState::new(&name, Some(path), has_swift_data);
                state.screen = Screen::Ide;
            }
            git::CloneEvent::Failed(err) => {
                state.clone_form.cancel_flag = None;
                state.clone_form.status = CloneStatus::Failed(err);
            }
            git::CloneEvent::Cancelled => {
                state.clone_form.cancel_flag = None;
                state.clone_form.status = CloneStatus::Idle;
            }
        },

        // Wizard handlers
        Message::WizardPlatformTab(tab) => {
            state.wizard.selected_platform = tab;
        }
        Message::WizardFilterChanged(filter) => {
            state.wizard.template_filter = filter;
        }
        Message::WizardSelectTemplate(id) => {
            state.wizard.selected_template_id = id;
        }
        Message::WizardNext => {
            state.wizard.step = WizardStep::ConfigureOptions;
        }
        Message::WizardPrevious => {
            state.wizard.step = WizardStep::SelectTemplate;
        }
        Message::WizardCancel => {
            state.screen = Screen::Welcome;
        }
        Message::WizardProductNameChanged(name) => {
            state.wizard.product_name = name;
        }
        Message::WizardTeamChanged(team) => {
            state.wizard.team = team;
        }
        Message::WizardOrgIdChanged(org) => {
            state.wizard.organization_id = org;
        }
        Message::WizardInterfaceChanged(interface) => {
            state.wizard.interface = interface;
        }
        Message::WizardLanguageChanged(lang) => {
            state.wizard.language = lang;
        }
        Message::WizardStorageChanged(storage) => {
            state.wizard.storage = storage;
        }
        Message::WizardToggleCloudKit(v) => {
            state.wizard.host_in_cloudkit = v;
        }
        Message::WizardToggleTests(v) => {
            state.wizard.include_tests = v;
        }
        Message::WizardFinish => {
            let start = Some(git::default_clone_parent());
            return Task::perform(dialogs::pick_folder(start), Message::WizardCreatedFolder);
        }
        Message::WizardCreatedFolder(Some(parent_folder)) => {
            let proj_name = if state.wizard.product_name.trim().is_empty() {
                "NewNcodeProject".to_string()
            } else {
                state.wizard.product_name.trim().to_string()
            };

            let config = NewProjectConfig {
                name: proj_name.clone(),
                organization_id: state.wizard.organization_id.clone(),
                language: state.wizard.language.clone(),
                interface: state.wizard.interface.clone(),
                storage: state.wizard.storage.clone(),
                include_tests: state.wizard.include_tests,
            };

            match create_project_on_disk(&parent_folder, &config) {
                Ok(created_project_path) => {
                    let has_swift_data = state.wizard.storage == "SwiftData";
                    push_recent(state, created_project_path.clone(), RecentKind::Folder);
                    state.ide = IdeState::new(&proj_name, Some(created_project_path), has_swift_data);
                    state.screen = Screen::Ide;
                }
                Err(err) => {
                    eprintln!("Failed to create project on disk: {err}");
                }
            }
        }
        Message::WizardCreatedFolder(None) => {}

        // IDE handlers
        Message::IdeBackToWelcome => {
            state.screen = Screen::Welcome;
        }
        Message::IdeToggleSidebar => {
            state.ide.sidebar_visible = !state.ide.sidebar_visible;
        }
        Message::IdeToggleCanvas => {
            state.ide.canvas_visible = !state.ide.canvas_visible;
            state.ide.canvas_user_hidden = !state.ide.canvas_visible;
            if state.ide.canvas_visible {
                state.ide.refresh_swiftui_preview();
            }
        }
        Message::IdeStartDragSplitter(kind) => {
            IS_DRAGGING_SPLITTER.store(true, Ordering::Relaxed);
            state.ide.dragging_splitter = Some(kind);
        }
        Message::EventOccurred(event) => match event {
            Event::Window(window::Event::Resized(size)) => {
                state.ide.window_size = size;
            }
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                state.ide.cursor_position = position;
                if let Some(kind) = state.ide.dragging_splitter {
                    match kind {
                        SplitterKind::Sidebar => {
                            let max_w = (state.ide.window_size.width * 0.45).max(260.0);
                            state.ide.sidebar_width = position.x.clamp(160.0, max_w);
                        }
                        SplitterKind::EditorCanvas => {
                            let left_offset = if state.ide.sidebar_visible {
                                state.ide.sidebar_width + 4.0
                            } else {
                                0.0
                            };
                            let avail = (state.ide.window_size.width - left_offset).max(320.0);
                            let rel_x = position.x - left_offset;
                            state.ide.editor_ratio = (rel_x / avail).clamp(0.28, 0.82);
                        }
                    }
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                IS_DRAGGING_SPLITTER.store(false, Ordering::Relaxed);
                state.ide.dragging_splitter = None;
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) => {
                if state.screen != Screen::Ide {
                    return Task::none();
                }
                let ctrl = modifiers.control() || modifiers.command();
                let shift = modifiers.shift();

                if ctrl {
                    match key.as_ref() {
                        keyboard::Key::Character("s") | keyboard::Key::Character("S") => {
                            state.ide.save_current_file();
                        }
                        keyboard::Key::Character("f") | keyboard::Key::Character("F") => {
                            state.ide.in_file_find_open = !state.ide.in_file_find_open;
                            if state.ide.in_file_find_open {
                                state.ide.goto_line_open = false;
                                state.ide.recompute_in_file_matches();
                            }
                        }
                        keyboard::Key::Character("g") | keyboard::Key::Character("G") => {
                            state.ide.goto_line_open = !state.ide.goto_line_open;
                            if state.ide.goto_line_open {
                                state.ide.in_file_find_open = false;
                            }
                        }
                        keyboard::Key::Character("z") | keyboard::Key::Character("Z") => {
                            if let Some(ref p) = state.ide.selected_path.clone()
                                && let Some(buf) = state.ide.buffers.get_mut(p)
                            {
                                let changed = if shift { buf.redo() } else { buf.undo() };
                                if changed {
                                    state.ide.sync_dirty_flag();
                                    state.ide.refresh_swiftui_preview();
                                }
                            }
                        }
                        keyboard::Key::Character("y") | keyboard::Key::Character("Y") => {
                            if let Some(ref p) = state.ide.selected_path.clone()
                                && let Some(buf) = state.ide.buffers.get_mut(p)
                                && buf.redo()
                            {
                                state.ide.sync_dirty_flag();
                                state.ide.refresh_swiftui_preview();
                            }
                        }
                        keyboard::Key::Character("/") => {
                            if state.ide.active_readonly_reason().is_none() {
                                state.ide.toggle_comment_current();
                                state.ide.refresh_swiftui_preview();
                            }
                        }
                        keyboard::Key::Character("d") | keyboard::Key::Character("D") => {
                            if state.ide.active_readonly_reason().is_none() {
                                state.ide.duplicate_selection_or_line();
                                state.ide.refresh_swiftui_preview();
                            }
                        }
                        keyboard::Key::Character("b") | keyboard::Key::Character("B") => {
                            state.ide.sidebar_visible = !state.ide.sidebar_visible;
                        }
                        keyboard::Key::Character("j") | keyboard::Key::Character("J") | keyboard::Key::Character("`") => {
                            state.ide.terminal_visible = !state.ide.terminal_visible;
                        }
                        keyboard::Key::Character("w") | keyboard::Key::Character("W") => {
                            if let Some(p) = state.ide.selected_path.clone() {
                                return update(state, Message::IdeCloseTab(p));
                            }
                        }
                        keyboard::Key::Character("o") | keyboard::Key::Character("O") if shift => {
                            state.ide.open_quickly_open = !state.ide.open_quickly_open;
                            if state.ide.open_quickly_open {
                                state.ide.open_quickly_query.clear();
                                state.ide.recompute_open_quickly();
                            }
                        }
                        keyboard::Key::Character("p") | keyboard::Key::Character("P") => {
                            state.ide.open_quickly_open = !state.ide.open_quickly_open;
                            if state.ide.open_quickly_open {
                                state.ide.open_quickly_query.clear();
                                state.ide.recompute_open_quickly();
                            }
                        }
                        _ => {}
                    }
                } else {
                    match key.as_ref() {
                        keyboard::Key::Named(keyboard::key::Named::Escape) => {
                            if state.ide.open_menu.is_some() {
                                state.ide.open_menu = None;
                            } else {
                                state.ide.menu_bar_expanded = false;
                            }
                            state.ide.device_picker_open = false;
                            state.ide.context_menu = None;
                            state.ide.in_file_find_open = false;
                            state.ide.goto_line_open = false;
                            state.ide.open_quickly_open = false;
                            state.ide.pending_close_tab = None;
                            state.ide.pending_close_window = false;
                        }
                        keyboard::Key::Named(keyboard::key::Named::Tab)
                            if !state.ide.show_project_settings
                                && !state.ide.in_file_find_open
                                && !state.ide.goto_line_open
                                && state.ide.active_readonly_reason().is_none() =>
                        {
                            state.ide.handle_tab_indent(shift);
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        Message::IdeSearchQueryChanged(q) => {
            state.ide.search_query = q;
            state.ide.run_workspace_search();
        }
        Message::IdeReplaceQueryChanged(r) => {
            state.ide.replace_query = r;
        }
        Message::IdeToggleCaseSensitive => {
            state.ide.search_case_sensitive = !state.ide.search_case_sensitive;
            state.ide.run_workspace_search();
        }
        Message::IdeToggleShowReplace => {
            state.ide.search_show_replace = !state.ide.search_show_replace;
        }
        Message::IdeReplaceAll => {
            state.ide.replace_all_in_workspace();
        }
        Message::IdeOpenContextMenu => {
            let x = f32::from_bits(LAST_CURSOR_X.load(Ordering::Relaxed));
            let y = f32::from_bits(LAST_CURSOR_Y.load(Ordering::Relaxed));
            state.ide.context_menu = Some(Point::new(x, y));
        }
        Message::IdeDismissContextMenu => {
            state.ide.context_menu = None;
        }
        Message::IdeContextAction(action) => {
            state.ide.context_menu = None;
            match action {
                ContextAction::Cut => {
                    if state.ide.active_readonly_reason().is_none()
                        && let Some(sel) = state.ide.active_content().selection()
                    {
                        if let Some(ref p) = state.ide.selected_path.clone()
                            && let Some(buf) = state.ide.buffers.get_mut(p)
                        {
                            buf.push_undo_snapshot();
                            buf.is_dirty = true;
                        }
                        state.ide.active_content_mut().perform(text_editor::Action::Edit(
                            text_editor::Edit::Backspace,
                        ));
                        state.ide.has_unsaved_changes = true;
                        return clipboard::write(sel);
                    }
                }
                ContextAction::Copy => {
                    if let Some(sel) = state.ide.active_content().selection() {
                        return clipboard::write(sel);
                    }
                }
                ContextAction::Paste => {
                    if state.ide.active_readonly_reason().is_none() {
                        return clipboard::read().map(Message::IdeClipboardPaste);
                    }
                }
                ContextAction::SelectAll => {
                    state.ide.active_content_mut().perform(text_editor::Action::SelectAll);
                }
                ContextAction::DuplicateLine => {
                    if state.ide.active_readonly_reason().is_none() {
                        state.ide.duplicate_selection_or_line();
                    }
                }
                ContextAction::ToggleComment => {
                    if state.ide.active_readonly_reason().is_none() {
                        state.ide.toggle_comment_current();
                    }
                }
                ContextAction::ToggleBookmark => {
                    state.ide.toggle_bookmark_at_cursor();
                }
                ContextAction::InsertSwiftUIView => {
                    if state.ide.active_readonly_reason().is_none() {
                        let snippet = "\nstruct NewSubview: View {\n    var body: some View {\n        VStack(spacing: 12) {\n            Text(\"Hello\")\n        }\n        .padding()\n    }\n}\n";
                        state.ide.active_content_mut().perform(text_editor::Action::Edit(
                            text_editor::Edit::Paste(Arc::new(snippet.to_string())),
                        ));
                        state.ide.has_unsaved_changes = true;
                    }
                }
                ContextAction::InsertSwiftUIPreview => {
                    if state.ide.active_readonly_reason().is_none() {
                        let snippet = "\n#Preview {\n    ContentView()\n}\n";
                        state.ide.active_content_mut().perform(text_editor::Action::Edit(
                            text_editor::Edit::Paste(Arc::new(snippet.to_string())),
                        ));
                        state.ide.has_unsaved_changes = true;
                    }
                }
                ContextAction::SaveFile => {
                    state.ide.save_current_file();
                }
            }
            state.ide.refresh_swiftui_preview();
        }
        Message::IdeClipboardPaste(Some(clip)) => {
            if state.ide.active_readonly_reason().is_none() {
                if let Some(ref p) = state.ide.selected_path.clone()
                    && let Some(buf) = state.ide.buffers.get_mut(p)
                {
                    buf.push_undo_snapshot();
                    buf.is_dirty = true;
                }
                state.ide.active_content_mut().perform(text_editor::Action::Edit(
                    text_editor::Edit::Paste(Arc::new(clip)),
                ));
                state.ide.has_unsaved_changes = true;
                state.ide.refresh_swiftui_preview();
            }
        }
        Message::IdeClipboardPaste(None) => {}
        Message::IdeDismissError => {
            state.ide.last_error = None;
        }
        Message::IdeConfirmDiscardTab => {
            if let Some(path) = state.ide.pending_close_tab.take() {
                state.ide.buffers.remove(&path);
                state.ide.open_tabs.retain(|p| p != &path);
                if state.ide.selected_path.as_ref() == Some(&path) {
                    if let Some(next) = state.ide.open_tabs.last().cloned() {
                        state.ide.open_file_path(next);
                    } else {
                        state.ide.selected_path = None;
                        state.ide.show_project_settings = false;
                    }
                }
            }
        }
        Message::IdeCancelDiscardTab => {
            state.ide.pending_close_tab = None;
        }
        Message::IdeConfirmCloseWindow => {
            state.ide.pending_close_window = false;
            return iced::exit();
        }
        Message::IdeCancelCloseWindow => {
            state.ide.pending_close_window = false;
        }
        Message::IdeToggleInFileFind => {
            state.ide.in_file_find_open = !state.ide.in_file_find_open;
            if state.ide.in_file_find_open {
                state.ide.goto_line_open = false;
                state.ide.recompute_in_file_matches();
            }
        }
        Message::IdeInFileFindChanged(q) => {
            state.ide.in_file_find_query = q;
            state.ide.recompute_in_file_matches();
        }
        Message::IdeInFileReplaceChanged(r) => {
            state.ide.in_file_replace_query = r;
        }
        Message::IdeInFileFindNext => {
            if !state.ide.in_file_matches.is_empty() {
                state.ide.in_file_match_idx = (state.ide.in_file_match_idx + 1) % state.ide.in_file_matches.len();
                let (line, _) = state.ide.in_file_matches[state.ide.in_file_match_idx];
                state.ide.jump_to_line(line + 1);
            }
        }
        Message::IdeInFileFindPrev => {
            if !state.ide.in_file_matches.is_empty() {
                let len = state.ide.in_file_matches.len();
                state.ide.in_file_match_idx = (state.ide.in_file_match_idx + len - 1) % len;
                let (line, _) = state.ide.in_file_matches[state.ide.in_file_match_idx];
                state.ide.jump_to_line(line + 1);
            }
        }
        Message::IdeInFileReplaceOne | Message::IdeInFileReplaceAll => {
            let q = state.ide.in_file_find_query.clone();
            if !q.is_empty() && state.ide.active_readonly_reason().is_none() {
                let r = state.ide.in_file_replace_query.clone();
                let current = state.ide.active_content().text();
                let updated = if matches!(message, Message::IdeInFileReplaceAll) {
                    replace_case_insensitive(&current, &q, &r)
                } else if let Some(pos) = current.to_lowercase().find(&q.to_lowercase()) {
                    format!("{}{}{}", &current[..pos], r, &current[pos + q.len()..])
                } else {
                    current.clone()
                };
                if updated != current {
                    if let Some(ref p) = state.ide.selected_path.clone()
                        && let Some(buf) = state.ide.buffers.get_mut(p)
                    {
                        buf.push_undo_snapshot();
                        buf.content = text_editor::Content::with_text(&updated);
                        buf.is_dirty = true;
                    } else {
                        state.ide.editor_content = text_editor::Content::with_text(&updated);
                    }
                    state.ide.has_unsaved_changes = true;
                    state.ide.recompute_in_file_matches();
                }
            }
        }
        Message::IdeToggleGotoLine => {
            state.ide.goto_line_open = !state.ide.goto_line_open;
            if state.ide.goto_line_open {
                state.ide.in_file_find_open = false;
            }
        }
        Message::IdeGotoLineChanged(val) => {
            state.ide.goto_line_input = val;
        }
        Message::IdeGotoLineSubmit => {
            if let Ok(line_num) = state.ide.goto_line_input.trim().parse::<usize>() {
                state.ide.jump_to_line(line_num);
                state.ide.goto_line_open = false;
            }
        }
        Message::IdeToggleOpenQuickly => {
            state.ide.open_quickly_open = !state.ide.open_quickly_open;
            if state.ide.open_quickly_open {
                state.ide.open_quickly_query.clear();
                state.ide.recompute_open_quickly();
            }
        }
        Message::IdeOpenQuicklyChanged(q) => {
            state.ide.open_quickly_query = q;
            state.ide.recompute_open_quickly();
        }
        Message::IdeOpenQuicklySubmit => {
            if let Some(first) = state.ide.open_quickly_results.first().cloned() {
                state.ide.open_quickly_open = false;
                state.ide.open_file_path(first);
            }
        }
        Message::IdeProjectScope(scope) => {
            state.ide.project_scope = scope;
        }
        Message::IdeProjectTab(tab) => {
            state.ide.project_tab = tab;
        }
        Message::IdeBuildSettingsFilterChanged(f) => {
            state.ide.build_settings_filter = f;
        }
        Message::IdeBuildSettingsScope(idx) => {
            state.ide.build_settings_scope = idx;
        }
        Message::IdeJumpToIssue(path, line) => {
            if path.exists() {
                state.ide.open_file_path(path);
                state.ide.jump_to_line(line);
            }
        }
        Message::IdeToggleTerminal => {
            state.ide.terminal_visible = !state.ide.terminal_visible;
        }
        Message::IdeTerminalTab(idx) => {
            state.ide.terminal_tab = idx;
        }
        Message::IdeToggleTerminalMaximize => {
            state.ide.terminal_maximized = !state.ide.terminal_maximized;
        }
        Message::IdeTerminalCommandChanged(cmd) => {
            state.ide.terminal_command = cmd;
        }
        Message::IdeTerminalRunCommand => {
            let cmd = state.ide.terminal_command.trim().to_string();
            if cmd.is_empty() {
                return Task::none();
            }
            let cwd = state
                .ide
                .project_path
                .clone()
                .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
            state.ide.terminal_visible = true;
            state.ide.terminal_running = true;
            state.ide.build_issues.clear();
            state.ide.terminal_output.push_str(&format!("\nPS {}> {cmd}\n", cwd.display()));
            state.ide.terminal_command.clear();
            let stream = terminal::run_shell_command(cmd, cwd);
            return Task::run(stream, Message::IdeTerminalStreamEvent);
        }
        Message::IdeTerminalClear => {
            state.ide.terminal_output.clear();
            state.ide.build_issues.clear();
        }
        Message::IdeTerminalStreamEvent(ev) => match ev {
            terminal::TerminalEvent::Started(pid) => {
                if let Ok(mut guard) = state.ide.running_pid.lock() {
                    *guard = Some(pid);
                }
            }
            terminal::TerminalEvent::Output(chunk) => {
                state.ide.terminal_output.push_str(&chunk);
                if state.ide.terminal_output.len() > 24000 {
                    let drain_to = state.ide.terminal_output.len() - 16000;
                    state.ide.terminal_output.drain(..drain_to);
                }
            }
            terminal::TerminalEvent::Exited(code) => {
                if let Ok(mut guard) = state.ide.running_pid.lock() {
                    *guard = None;
                }
                state.ide.terminal_running = false;
                state.ide.is_running = false;
                state.ide.build_status = if code == 0 { "Succeeded".into() } else { format!("Exited ({code})") };
                state.ide.terminal_output.push_str(&format!("[Process exited with code {code}]\n"));
                if let Some(ref root) = state.ide.project_path {
                    state.ide.build_issues = terminal::parse_build_issues(&state.ide.terminal_output, root);
                    state.ide.git_status_map = terminal::read_git_status(root);
                }
            }
        }
        Message::IdeSourceControlTab(idx) => {
            state.ide.source_control_tab = idx;
        }
        Message::IdeReportsTab(idx) => {
            state.ide.reports_tab = idx;
        }
        Message::IdeToggleBookmark => {
            state.ide.toggle_bookmark_at_cursor();
        }
        Message::IdeRemoveBookmark(idx) => {
            if idx < state.ide.bookmarks.len() {
                state.ide.bookmarks.remove(idx);
            }
        }
        Message::IdeGitStatusLoaded(map) => {
            state.ide.git_status_map = map;
        }
        Message::IdeGitInit => {
            if let Some(ref root) = state.ide.project_path {
                match terminal::git_init(root) {
                    Ok(branch) => {
                        state.ide.git_branch = Some(branch);
                        state.ide.git_status_map = terminal::read_git_status(root);
                        state.ide.last_error = None;
                    }
                    Err(e) => {
                        state.ide.last_error = Some(e);
                    }
                }
            }
        }
        Message::IdeGitCommitMsgChanged(msg) => {
            state.ide.git_commit_msg = msg;
        }
        Message::IdeGitStageAndCommit => {
            let Some(ref root) = state.ide.project_path else {
                return Task::none();
            };
            let msg = state.ide.git_commit_msg.trim().to_string();
            if msg.is_empty() {
                state.ide.last_error = Some("Enter a commit message first.".into());
                return Task::none();
            }
            let safe_msg = msg.replace('"', "\\\"");
            let cmd = format!("git add -A && git commit -m \"{safe_msg}\"");
            state.ide.terminal_visible = true;
            state.ide.terminal_running = true;
            state.ide.terminal_output.push_str(&format!("\n$ {cmd}\n"));
            state.ide.git_commit_msg.clear();
            let stream = terminal::run_shell_command(cmd, root.clone());
            return Task::run(stream, Message::IdeTerminalStreamEvent);
        }
        Message::IdeGitPush => {
            if let Some(ref root) = state.ide.project_path {
                state.ide.terminal_visible = true;
                state.ide.terminal_running = true;
                state.ide.terminal_output.push_str("\n$ git push\n");
                let stream = terminal::run_shell_command("git push".into(), root.clone());
                return Task::run(stream, Message::IdeTerminalStreamEvent);
            }
        }
        Message::IdePbxBundleIdChanged(v) => {
            if let Some(ref mut pbx) = state.ide.pbx_settings {
                pbx.bundle_id = v;
            }
        }
        Message::IdePbxDeploymentTargetChanged(v) => {
            if let Some(ref mut pbx) = state.ide.pbx_settings {
                pbx.deployment_target = v;
            }
        }
        Message::IdePbxVersionChanged(v) => {
            if let Some(ref mut pbx) = state.ide.pbx_settings {
                pbx.marketing_version = v;
            }
        }
        Message::IdePbxBuildChanged(v) => {
            if let Some(ref mut pbx) = state.ide.pbx_settings {
                pbx.build_number = v;
            }
        }
        Message::IdePbxSave => {
            if let Some(ref pbx) = state.ide.pbx_settings {
                match terminal::save_pbx_settings(pbx) {
                    Ok(()) => {
                        state.ide.build_status = "pbxproj Saved".into();
                        state.ide.last_error = None;
                    }
                    Err(e) => {
                        state.ide.last_error = Some(e);
                    }
                }
            }
        }
        Message::IdeNavigatorTab(idx) => {
            state.ide.active_navigator_tab = idx;
            if idx == 6
                && let Some(ref root) = state.ide.project_path
            {
                state.ide.git_commits = terminal::read_git_log(root);
            }
        }
        Message::IdeFilterChanged(filter) => {
            state.ide.sidebar_filter = filter;
        }
        Message::IdeToggleFolder(path) => {
            state.ide.toggle_folder(&path);
        }
        Message::IdeSelectFile(path) => {
            state.ide.open_quickly_open = false;
            state.ide.open_file_path(path);
        }
        Message::IdeSelectProjectRoot => {
            state.ide.selected_item = IdeItem::ProjectRoot;
            state.ide.selected_path = state.ide.project_path.clone();
            state.ide.show_project_settings = true;
        }
        Message::IdeCloseTab(path) => {
            if state.ide.is_tab_dirty(&path) {
                state.ide.pending_close_tab = Some(path);
                return Task::none();
            }
            state.ide.buffers.remove(&path);
            state.ide.open_tabs.retain(|p| p != &path);
            if state.ide.selected_path.as_ref() == Some(&path) {
                if let Some(next) = state.ide.open_tabs.last().cloned() {
                    state.ide.open_file_path(next);
                } else {
                    state.ide.selected_path = None;
                    state.ide.show_project_settings = false;
                }
            }
        }
        Message::IdeSaveCurrentFile => {
            state.ide.save_current_file();
        }
        Message::IdeRefreshTree => {
            state.ide.refresh_tree();
            if let Some(root) = state.ide.project_path.clone() {
                return Task::perform(
                    async move { terminal::read_git_status(&root) },
                    Message::IdeGitStatusLoaded,
                );
            }
        }
        Message::IdeSelectItem(item) => {
            state.ide.load_file(item);
        }
        Message::IdeSettingsTab(tab) => {
            state.ide.settings_tab = tab;
        }
        Message::IdeEditorAction(action) => {
            let is_edit = action.is_edit();
            if is_edit && state.ide.active_readonly_reason().is_some() {
                return Task::none();
            }

            // Intercept Enter for auto-indentation & auto-close pairs
            if let text_editor::Action::Edit(text_editor::Edit::Enter) = action {
                state.ide.handle_auto_indent_enter();
                state.ide.build_status = "Edited".into();
                state.ide.refresh_swiftui_preview();
                return Task::none();
            }

            if let text_editor::Action::Edit(text_editor::Edit::Insert(ch)) = &action {
                let pair = match ch {
                    '(' => Some(')'),
                    '[' => Some(']'),
                    '{' => Some('}'),
                    '"' => Some('"'),
                    _ => None,
                };
                if let Some(close_ch) = pair {
                    if let Some(ref p) = state.ide.selected_path.clone()
                        && let Some(buf) = state.ide.buffers.get_mut(p)
                    {
                        buf.push_undo_snapshot();
                        buf.is_dirty = true;
                    }
                    let content = state.ide.active_content_mut();
                    content.perform(text_editor::Action::Edit(text_editor::Edit::Insert(*ch)));
                    content.perform(text_editor::Action::Edit(text_editor::Edit::Insert(close_ch)));
                    content.perform(text_editor::Action::Move(text_editor::Motion::Left));
                    state.ide.has_unsaved_changes = true;
                    state.ide.build_status = "Edited".into();
                    state.ide.refresh_swiftui_preview();
                    return Task::none();
                }
            }

            if is_edit {
                if let Some(ref p) = state.ide.selected_path.clone()
                    && let Some(buf) = state.ide.buffers.get_mut(p)
                {
                    buf.push_undo_snapshot();
                    buf.is_dirty = true;
                    buf.content.perform(action);
                    buf.refresh_gutter_cache();
                } else {
                    state.ide.editor_content.perform(action);
                }
                state.ide.has_unsaved_changes = true;
                state.ide.build_status = "Edited".into();
                state.ide.refresh_swiftui_preview();
                return Task::none();
            }

            state.ide.active_content_mut().perform(action);
        }
        Message::IdeRunProject => {
            let cwd = state
                .ide
                .project_path
                .clone()
                .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
            let cmd = terminal::detect_run_command(
                &cwd,
                state.ide.selected_path.as_ref(),
                state.ide.project_kind.as_ref().map(|d| &d.primary),
            );
            state.ide.is_running = true;
            state.ide.terminal_visible = true;
            state.ide.terminal_running = true;
            state.ide.build_issues.clear();
            state.ide.build_status = "Running...".into();
            state.ide.terminal_output.push_str(&format!("\nPS {}> {cmd}\n", cwd.display()));
            let stream = terminal::run_shell_command(cmd, cwd);
            return Task::run(stream, Message::IdeTerminalStreamEvent);
        }
        Message::IdeStopProject => {
            terminal::kill_process_by_pid(&state.ide.running_pid);
            state.ide.is_running = false;
            state.ide.terminal_running = false;
            state.ide.build_status = "Stopped".into();
        }
        Message::SwiftCheckFinished(status) => {
            state.swift_status = Some(status);
        }
        Message::SwiftInstallDismissed => {
            state.swift_modal_dismissed = true;
        }
        Message::SwiftInstallOpenWebsite => {
            state.swift_modal_dismissed = true;
            crate::services::swift_env::open_swift_install_page();
        }
        Message::IdeToggleMenuBar => {
            state.ide.menu_bar_expanded = !state.ide.menu_bar_expanded;
            if !state.ide.menu_bar_expanded {
                state.ide.open_menu = None;
            }
        }
        Message::IdeOpenMenu(kind) => {
            if state.ide.open_menu == Some(kind) {
                state.ide.open_menu = None;
            } else {
                state.ide.open_menu = Some(kind);
            }
        }
        Message::IdeHoverMenu(kind) => {
            if state.ide.open_menu.is_some() {
                state.ide.open_menu = Some(kind);
            }
        }
        Message::IdeCloseMenu => {
            state.ide.open_menu = None;
        }
        Message::IdeMenuPick(inner) => {
            state.ide.open_menu = None;
            state.ide.menu_bar_expanded = false;
            return update(state, *inner);
        }
        Message::IdeToggleDevicePicker => {
            state.ide.device_picker_open = !state.ide.device_picker_open;
            if state.ide.device_picker_open {
                state.ide.open_menu = None;
                state.ide.context_menu = None;
            }
        }
        Message::IdeSelectDevice(idx) => {
            let max_idx = devices::PROFILES.len().saturating_sub(1);
            state.ide.selected_device_idx = idx.min(max_idx);
            state.ide.device_picker_open = false;
        }
        Message::IdeCloseDevicePicker => {
            state.ide.device_picker_open = false;
        }
        Message::IdeUndo => {
            if let Some(ref p) = state.ide.selected_path.clone()
                && let Some(buf) = state.ide.buffers.get_mut(p)
                && buf.undo()
            {
                state.ide.sync_dirty_flag();
                state.ide.refresh_swiftui_preview();
            }
        }
        Message::IdeRedo => {
            if let Some(ref p) = state.ide.selected_path.clone()
                && let Some(buf) = state.ide.buffers.get_mut(p)
                && buf.redo()
            {
                state.ide.sync_dirty_flag();
                state.ide.refresh_swiftui_preview();
            }
        }
        Message::IdeToggleCanvasAppearance => {
            state.ide.canvas_dark_mode = !state.ide.canvas_dark_mode;
        }
        Message::IdePreviewToggle(key, val) => {
            state.ide.preview_state.toggles.insert(key, val);
        }
        Message::IdePreviewTextChanged(key, val) => {
            state.ide.preview_state.text_fields.insert(key, val);
        }
        Message::IdePreviewButtonTap(label) => {
            state.ide.preview_state.last_tap = Some(label);
        }
    }

    Task::none()
}

pub fn title(state: &State) -> String {
    match state.screen {
        Screen::Welcome => "Welcome to Ncode".into(),
        Screen::Clone => "Clone Repository — Ncode".into(),
        Screen::NewProjectWizard => "New Project — Ncode".into(),
        Screen::Ide => {
            if state.ide.show_project_settings {
                format!("{} — Project Settings — Ncode", state.ide.project_name)
            } else {
                format!("{} — {} — Ncode", state.ide.current_file_name, state.ide.project_name)
            }
        }
    }
}

pub fn subscription(state: &State) -> Subscription<Message> {
    let events = iced::event::listen_with(|event, _status, _id| match &event {
        Event::Mouse(mouse::Event::CursorMoved { position }) => {
            LAST_CURSOR_X.store(position.x.to_bits(), Ordering::Relaxed);
            LAST_CURSOR_Y.store(position.y.to_bits(), Ordering::Relaxed);
            if IS_DRAGGING_SPLITTER.load(Ordering::Relaxed) {
                Some(Message::EventOccurred(event))
            } else {
                None
            }
        }
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
            if IS_DRAGGING_SPLITTER.load(Ordering::Relaxed) {
                Some(Message::EventOccurred(event))
            } else {
                None
            }
        }
        Event::Window(window::Event::Resized(_))
        | Event::Keyboard(keyboard::Event::KeyPressed { .. }) => {
            Some(Message::EventOccurred(event))
        }
        _ => None,
    });

    if state.screen == Screen::Clone && matches!(state.clone_form.status, CloneStatus::Verifying { .. }) {
        let ticker = iced::window::frames().map(|_| Message::CloneVerifyTick);
        Subscription::batch([events, ticker])
    } else {
        events
    }
}

pub fn view(state: &State) -> Element<'_, Message> {
    match state.screen {
        Screen::Welcome => welcome::view(state),
        Screen::Clone => clone_dialog::view(state),
        Screen::NewProjectWizard => project_wizard::view(state),
        Screen::Ide => workspace::view(state),
    }
}

fn push_recent(state: &mut State, path: PathBuf, kind: RecentKind) {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| path.display().to_string());

    state.recent_entries.retain(|entry| entry.path != path);
    state.recent_entries.insert(0, RecentEntry { name, path, kind });
    state.recent_entries.truncate(12);
}
