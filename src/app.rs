//! Application state, messages, update logic, and view routing.

use crate::services::{dialogs, git};
use crate::templates::PlatformTab;
use crate::views::ide::workspace;
use crate::views::{clone_dialog, project_wizard, welcome};
use iced::widget::{mouse_area, text_editor};
use iced::{window, Element, Task};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdeItem {
    ProjectRoot,
    AppSwift,
    ContentViewSwift,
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

pub struct IdeState {
    pub project_name: String,
    pub selected_item: IdeItem,
    pub settings_tab: IdeTab,
    pub editor_content: text_editor::Content,
}

impl IdeState {
    pub fn new(project_name: &str) -> Self {
        let initial_code = format!(
            "//\n// ContentView.swift\n// {}\n//\n// Created by Ncode on 28/4/24.\n//\n\nimport SwiftUI\n\nstruct ContentView: View {{\n    var body: some View {{\n        VStack {{\n            Image(systemName: \"globe\")\n                .imageScale(.large)\n                .foregroundStyle(.tint)\n            Text(\"Hello, world!\")\n        }}\n        .padding()\n    }}\n}}\n\n#Preview {{\n    ContentView()\n}}\n",
            project_name
        );

        Self {
            project_name: project_name.to_string(),
            selected_item: IdeItem::ContentViewSwift,
            settings_tab: IdeTab::General,
            editor_content: text_editor::Content::with_text(&initial_code),
        }
    }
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
    Cloning { percent: f32, stage: String },
    Completed(PathBuf),
    Failed(String),
}

pub struct CloneFormState {
    pub url: String,
    pub parent_dir: PathBuf,
    pub folder_name: String,
    pub custom_folder_name: bool,
    pub status: CloneStatus,
    pub cancel_flag: Option<Arc<AtomicBool>>,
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
        }
    }

    pub fn target_path(&self) -> PathBuf {
        if self.folder_name.trim().is_empty() {
            self.parent_dir.clone()
        } else {
            self.parent_dir.join(self.folder_name.trim())
        }
    }

    pub fn is_valid(&self) -> bool {
        !self.url.trim().is_empty()
            && !self.folder_name.trim().is_empty()
            && !self.parent_dir.as_os_str().is_empty()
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
            ide: IdeState::new("CursoiOS"),
        }
    }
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
    CloneParentDirChanged(String),
    CloneFolderNameChanged(String),
    PickCloneDestination,
    CloneDestinationPicked(Option<PathBuf>),
    StartClone,
    CancelClone,
    CloneStreamEvent(git::CloneEvent),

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
    IdeSelectItem(IdeItem),
    IdeSettingsTab(IdeTab),
    IdeEditorAction(text_editor::Action),
    IdeRunProject,
    IdeStopProject,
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
                state.ide = IdeState::new(&entry.name);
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
            state.ide = IdeState::new(&name);
            push_recent(state, path, RecentKind::Folder);
            state.screen = Screen::Ide;
        }
        Message::OpenFilePicked(Some(path)) => {
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "File".into());
            state.ide = IdeState::new(&name);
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
            if !state.clone_form.custom_folder_name {
                state.clone_form.folder_name =
                    git::repo_name_from_url(&url).unwrap_or_default();
            }
            state.clone_form.url = url;
        }
        Message::CloneParentDirChanged(path) => {
            state.clone_form.parent_dir = PathBuf::from(path);
        }
        Message::CloneFolderNameChanged(name) => {
            state.clone_form.custom_folder_name = !name.trim().is_empty();
            state.clone_form.folder_name = name;
        }
        Message::PickCloneDestination => {
            let start = Some(state.clone_form.parent_dir.clone());
            return Task::perform(dialogs::pick_folder(start), Message::CloneDestinationPicked);
        }
        Message::CloneDestinationPicked(Some(path)) => {
            state.clone_form.parent_dir = path;
        }
        Message::CloneDestinationPicked(None) => {}
        Message::StartClone => {
            if !state.clone_form.is_valid() {
                return Task::none();
            }
            let cancel_flag = Arc::new(AtomicBool::new(false));
            state.clone_form.cancel_flag = Some(Arc::clone(&cancel_flag));
            state.clone_form.status = CloneStatus::Cloning {
                percent: 4.0,
                stage: "Starting git clone...".into(),
            };

            let stream = git::clone_repository(
                state.clone_form.url.clone(),
                state.clone_form.parent_dir.clone(),
                state.clone_form.folder_name.clone(),
                cancel_flag,
            );
            return Task::run(stream, Message::CloneStreamEvent);
        }
        Message::CancelClone => {
            if let Some(flag) = &state.clone_form.cancel_flag {
                flag.store(true, Ordering::Relaxed);
            }
        }
        Message::CloneStreamEvent(event) => match event {
            git::CloneEvent::Progress { percent, stage } => {
                state.clone_form.status = CloneStatus::Cloning { percent, stage };
            }
            git::CloneEvent::Finished(path) => {
                state.clone_form.cancel_flag = None;
                state.clone_form.status = CloneStatus::Completed(path.clone());
                push_recent(state, path, RecentKind::Folder);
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
        Message::WizardCreatedFolder(Some(folder)) => {
            let proj_name = if state.wizard.product_name.trim().is_empty() {
                "NewNcodeProject".to_string()
            } else {
                state.wizard.product_name.trim().to_string()
            };
            let project_path = folder.join(&proj_name);
            let _ = std::fs::create_dir_all(&project_path);
            push_recent(state, project_path, RecentKind::Folder);
            state.ide = IdeState::new(&proj_name);
            state.screen = Screen::Ide;
        }
        Message::WizardCreatedFolder(None) => {}

        // IDE handlers
        Message::IdeBackToWelcome => {
            state.screen = Screen::Welcome;
        }
        Message::IdeSelectItem(item) => {
            state.ide.selected_item = item;
        }
        Message::IdeSettingsTab(tab) => {
            state.ide.settings_tab = tab;
        }
        Message::IdeEditorAction(action) => {
            state.ide.editor_content.perform(action);
        }
        Message::IdeRunProject | Message::IdeStopProject => {}
    }

    Task::none()
}

pub fn view(state: &State) -> Element<'_, Message> {
    let content = match state.screen {
        Screen::Welcome => welcome::view(state),
        Screen::Clone => clone_dialog::view(state),
        Screen::NewProjectWizard => project_wizard::view(state),
        Screen::Ide => workspace::view(state),
    };

    mouse_area(content)
        .on_press(Message::DragWindow)
        .into()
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
