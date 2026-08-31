use crate::models::FileItem;
use anyhow::{Context, Result};
use std::path::Path;
use tokio::fs;

/// Lists the contents of a directory.
pub async fn list_directory<P: AsRef<Path>>(path: P) -> Result<Vec<FileItem>> {
    let mut entries = fs::read_dir(path.as_ref()).await?;
    let mut items = Vec::new();

    while let Some(entry) = entries.next_entry().await? {
        let path = entry.path();
        if let Ok(metadata) = entry.metadata().await {
            items.push(FileItem::new(path, metadata));
        }
    }

    // Sort: directories first, then alphabetical
    items.sort_by(|a, b| {
        let a_is_dir = a.is_dir();
        let b_is_dir = b.is_dir();

        if a_is_dir && !b_is_dir {
            std::cmp::Ordering::Less
        } else if !a_is_dir && b_is_dir {
            std::cmp::Ordering::Greater
        } else {
            a.name.to_lowercase().cmp(&b.name.to_lowercase())
        }
    });

    // Attach Git Status if in a git repo
    if let Ok(output) = std::process::Command::new("git")
        .arg("status")
        .arg("--porcelain")
        .current_dir(path.as_ref())
        .output()
    {
        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);

            for line in stdout.lines() {
                if line.len() > 3 {
                    let status = &line[0..2];
                    let file_path = &line[3..];

                    // We only want the first component for matching against the current dir items
                    let top_level_name = file_path.split('/').next().unwrap_or(file_path);

                    if let Some(item) = items.iter_mut().find(|i| i.name == top_level_name) {
                        // If it's a directory and multiple files are changed inside, we just mark it as modified
                        if item.git_status.is_none() {
                            item.git_status = Some(status.to_string());
                        }
                    }
                }
            }
        }
    }

    Ok(items)
}

/// Helper function to perform a file operation safely (e.g. move to trash)
pub fn move_to_trash<P: AsRef<Path>>(path: P) -> Result<()> {
    trash::delete(path).context("Failed to move item to trash")
}

/// Write current file names to a temporary file for bulk renaming
pub fn prepare_bulk_rename(files: &[FileItem]) -> Result<std::path::PathBuf> {
    use std::io::Write;
    let temp_dir = std::env::temp_dir();
    let temp_file = temp_dir.join(format!("flashfm_rename_{}.txt", std::process::id()));

    let mut file = std::fs::File::create(&temp_file)?;
    for item in files {
        writeln!(file, "{}", item.name)?;
    }

    Ok(temp_file)
}

/// Apply bulk rename by comparing the edited file with the original files
pub fn apply_bulk_rename(original_files: &[FileItem], temp_file: &Path) -> Result<usize> {
    let content = std::fs::read_to_string(temp_file)?;
    let new_names: Vec<&str> = content.lines().collect();

    if new_names.len() != original_files.len() {
        return Err(anyhow::anyhow!(
            "Line count mismatch. Renaming aborted to prevent data loss."
        ));
    }

    let mut rename_count = 0;

    for (i, original) in original_files.iter().enumerate() {
        let new_name = new_names[i];
        if new_name != original.name && !new_name.trim().is_empty() {
            if let Some(parent) = original.path.parent() {
                let new_path = parent.join(new_name);
                if std::fs::rename(&original.path, &new_path).is_ok() {
                    rename_count += 1;
                }
            }
        }
    }

    // Clean up temp file
    let _ = std::fs::remove_file(temp_file);

    Ok(rename_count)
}
