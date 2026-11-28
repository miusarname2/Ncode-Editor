//! Native OS file and folder picker dialogs.

use std::path::PathBuf;

/// Opens a native folder picker dialog.
pub async fn pick_folder(starting_dir: Option<PathBuf>) -> Option<PathBuf> {
    let mut dialog = rfd::AsyncFileDialog::new().set_title("Select Folder");
    if let Some(dir) = starting_dir
        && dir.exists()
    {
        dialog = dialog.set_directory(dir);
    }
    dialog.pick_folder().await.map(|handle| handle.path().to_path_buf())
}

/// Opens a native file picker dialog.
pub async fn pick_file(starting_dir: Option<PathBuf>) -> Option<PathBuf> {
    let mut dialog = rfd::AsyncFileDialog::new().set_title("Select File");
    if let Some(dir) = starting_dir
        && dir.exists()
    {
        dialog = dialog.set_directory(dir);
    }
    dialog.pick_file().await.map(|handle| handle.path().to_path_buf())
}
