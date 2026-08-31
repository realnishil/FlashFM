use crate::app::{App, AppMode};
use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use std::time::Duration;

pub async fn handle_events(app: &mut App) -> Result<()> {
    if event::poll(Duration::from_millis(50))? {
        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                if let Some(engine) = &app.plugin_engine {
                    engine.trigger_event("key_pressed", &format!("{:?}", key.code));
                }

                match app.mode {
                    AppMode::Welcome => {
                        // Any key exits welcome mode for now
                        app.mode = AppMode::Normal;
                    }
                    AppMode::Normal => {
                        // Dismiss popup if active
                        if app.hash_popup.is_some() {
                            app.hash_popup = None;
                            return Ok(());
                        }

                        match key.code {
                            KeyCode::Char('j') | KeyCode::Down => app.next(),
                            KeyCode::Char('k') | KeyCode::Up => app.previous(),
                            KeyCode::Char('h') | KeyCode::Backspace => app.go_up().await?,
                            KeyCode::Char('l') | KeyCode::Enter => app.enter_dir().await?,
                            KeyCode::Char('g') => {
                                // Basic 'gg' logic (simplified for now to just go to top)
                                app.selected_index = 0;
                            }
                            KeyCode::Char('G') => {
                                if !app.files.is_empty() {
                                    app.selected_index = app.files.len() - 1;
                                }
                            }
                            KeyCode::Char('R') => {
                                if !app.files.is_empty() {
                                    app.bulk_rename_trigger = true;
                                }
                            }
                            KeyCode::Char('y') => {
                                if let Some(item) = app.files.get(app.selected_index).cloned() {
                                    app.clipboard = Some((item.path.clone(), false));
                                    app.error_msg = Some(format!("Yanked {}", item.name));
                                }
                            }
                            KeyCode::Char('x') => {
                                if let Some(item) = app.files.get(app.selected_index).cloned() {
                                    app.clipboard = Some((item.path.clone(), true));
                                    app.error_msg = Some(format!("Cut {}", item.name));
                                }
                            }
                            KeyCode::Char('p') => {
                                if let Some((src, is_cut)) = app.clipboard.clone() {
                                    if let Some(file_name) = src.file_name() {
                                        let dest = app.current_path.join(file_name);
                                        let action = if is_cut {
                                            flashfm_core::tasks::TaskAction::Move {
                                                src: src.clone(),
                                                dest,
                                            }
                                        } else {
                                            flashfm_core::tasks::TaskAction::Copy {
                                                src: src.clone(),
                                                dest,
                                            }
                                        };
                                        app.task_manager.submit(action).await;
                                        app.error_msg =
                                            Some("Task submitted to background".to_string());
                                        if is_cut {
                                            app.clipboard = None; // Clear clipboard on paste if cut
                                        }
                                    }
                                } else {
                                    app.error_msg = Some("Clipboard is empty".to_string());
                                }
                            }
                            KeyCode::Char('t') => {
                                app.mode = AppMode::Tasks;
                            }
                            KeyCode::Char('d') => {
                                if let Some(item) = app.files.get(app.selected_index).cloned() {
                                    if let Ok(output) = std::process::Command::new("git")
                                        .arg("diff")
                                        .arg(&item.path)
                                        .current_dir(&app.current_path)
                                        .output()
                                    {
                                        if output.status.success() {
                                            let diff = String::from_utf8_lossy(&output.stdout)
                                                .into_owned();
                                            if diff.is_empty() {
                                                app.preview_content =
                                                    Some("No git diff available".to_string());
                                            } else {
                                                app.preview_content = Some(diff);
                                            }
                                        } else {
                                            app.preview_content =
                                                Some("Failed to generate git diff".to_string());
                                        }
                                    }
                                }
                            }
                            KeyCode::Char('r') => {
                                // Rename stub
                                app.error_msg = Some("Rename not implemented".to_string());
                            }
                            KeyCode::Char(':') => {
                                app.mode = AppMode::Command;
                                app.input_buffer.clear();
                            }
                            KeyCode::Char('f') => {
                                if key.modifiers.contains(KeyModifiers::CONTROL) {
                                    app.mode = AppMode::FuzzySearch;
                                    app.fuzzy_query.clear();
                                    app.fuzzy_results.clear();
                                    app.fuzzy_selected_index = 0;
                                    // Build cache once
                                    if let Ok(root) = std::env::current_dir() {
                                        app.fuzzy_cache = flashfm_core::fuzzy::build_cache(&root);
                                    }
                                }
                            }
                            KeyCode::Esc => {
                                app.error_msg = None;
                            }
                            _ => {}
                        }
                    }
                    AppMode::Command | AppMode::Search => {
                        match key.code {
                            KeyCode::Esc => {
                                app.mode = AppMode::Normal;
                                app.input_buffer.clear();
                            }
                            KeyCode::Char(c) => {
                                app.input_buffer.push(c);
                            }
                            KeyCode::Backspace => {
                                app.input_buffer.pop();
                            }
                            KeyCode::Enter => {
                                // Execute command or search
                                if matches!(app.mode, AppMode::Command) {
                                    let cmd = app
                                        .input_buffer
                                        .trim()
                                        .trim_start_matches(':')
                                        .trim()
                                        .to_string();
                                    // Handle command (stub)
                                    if cmd == "q!" {
                                        app.quit();
                                    } else if cmd == "fmode" {
                                        app.dfir_mode = !app.dfir_mode;
                                        app.refresh().await;
                                    } else if cmd == "f" {
                                        if let Some(item) =
                                            app.files.get(app.selected_index).cloned()
                                        {
                                            if !item.is_dir() {
                                                app.error_msg =
                                                    Some("Generating hashes...".to_string());

                                                // Wait for hashes and set popup
                                                match flashfm_dfir::hashing::generate_hashes(
                                                    &item.path,
                                                )
                                                .await
                                                {
                                                    Ok(hashes) => {
                                                        app.hash_popup = Some(hashes);
                                                        app.error_msg = None;
                                                    }
                                                    Err(e) => {
                                                        app.error_msg =
                                                            Some(format!("Hashing failed: {}", e));
                                                    }
                                                }
                                            } else {
                                                app.error_msg =
                                                    Some("Cannot hash a directory".to_string());
                                            }
                                        }
                                    } else if cmd == "yara" {
                                        if let Some(item) =
                                            app.files.get(app.selected_index).cloned()
                                        {
                                            if !item.is_dir() {
                                                app.error_msg =
                                                    Some("Running YARA scan...".to_string());
                                                match flashfm_dfir::yara::scan_file(&item.path) {
                                                    Ok(matches) => {
                                                        if matches.is_empty() {
                                                            app.error_msg = Some(
                                                                "YARA Scan: Clean (No matches)"
                                                                    .to_string(),
                                                            );
                                                        } else {
                                                            app.error_msg = Some(format!(
                                                                "YARA Matches: {}",
                                                                matches.join(", ")
                                                            ));
                                                        }
                                                    }
                                                    Err(e) => {
                                                        app.error_msg =
                                                            Some(format!("YARA failed: {}", e));
                                                    }
                                                }
                                            } else {
                                                app.error_msg = Some(
                                                    "Cannot run YARA on a directory".to_string(),
                                                );
                                            }
                                        }
                                    } else {
                                        app.error_msg = Some(format!("Unknown command: {}", cmd));
                                    }
                                }
                                app.mode = AppMode::Normal;
                                app.input_buffer.clear();
                            }
                            _ => {}
                        }
                    }
                    AppMode::FuzzySearch => {
                        match key.code {
                            KeyCode::Esc => {
                                app.mode = AppMode::Normal;
                                app.fuzzy_query.clear();
                            }
                            KeyCode::Char(c) => {
                                app.fuzzy_query.push(c);
                                if let Ok(root) = std::env::current_dir() {
                                    app.fuzzy_results = flashfm_core::fuzzy::search_cache(
                                        &root,
                                        &app.fuzzy_cache,
                                        &app.fuzzy_query,
                                    );
                                }
                                app.fuzzy_selected_index = 0;
                            }
                            KeyCode::Backspace => {
                                app.fuzzy_query.pop();
                                if let Ok(root) = std::env::current_dir() {
                                    app.fuzzy_results = flashfm_core::fuzzy::search_cache(
                                        &root,
                                        &app.fuzzy_cache,
                                        &app.fuzzy_query,
                                    );
                                }
                                app.fuzzy_selected_index = 0;
                            }
                            KeyCode::Down => {
                                if !app.fuzzy_results.is_empty()
                                    && app.fuzzy_selected_index < app.fuzzy_results.len() - 1
                                {
                                    app.fuzzy_selected_index += 1;
                                }
                            }
                            KeyCode::Up => {
                                if app.fuzzy_selected_index > 0 {
                                    app.fuzzy_selected_index -= 1;
                                }
                            }
                            KeyCode::Enter => {
                                if let Some(path) =
                                    app.fuzzy_results.get(app.fuzzy_selected_index).cloned()
                                {
                                    if let Some(parent) = path.parent() {
                                        app.current_path = parent.to_path_buf();
                                        app.refresh().await;

                                        // Try to select the file in the list
                                        if let Some(pos) =
                                            app.files.iter().position(|f| f.path == path)
                                        {
                                            app.selected_index = pos;
                                        }

                                        // Then open it
                                        app.file_to_open = Some(path);
                                    }
                                }
                                app.mode = AppMode::Normal;
                                app.fuzzy_query.clear();
                            }
                            _ => {}
                        }
                    }
                    AppMode::Tasks => match key.code {
                        KeyCode::Esc | KeyCode::Char('t') => {
                            app.mode = AppMode::Normal;
                        }
                        _ => {}
                    },
                }
            }
        }

        // Process plugin messages
        if let Some(engine) = &app.plugin_engine {
            let mut q = engine.messages.lock().unwrap();
            if let Some(msg) = q.pop() {
                app.error_msg = Some(format!("[LUA] {}", msg));
            }
        }
    }
    Ok(())
}
