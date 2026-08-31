use crate::app::{App, AppMode};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, Paragraph, Wrap},
    Frame,
};

pub fn draw(f: &mut Frame, app: &mut App) {
    if app.mode == AppMode::Welcome {
        draw_welcome_screen(f, app);
        return;
    }

    // Fuzzy search overlay takes precedence over everything
    if app.mode == AppMode::FuzzySearch {
        draw_fuzzy_search(f, app);
        return;
    }

    // Tasks overlay takes precedence over everything except Welcome and FuzzySearch
    if app.mode == AppMode::Tasks {
        draw_tasks(f, app);
        return;
    }

    let t = &app.theme;

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints(
            [
                Constraint::Length(3), // Top Bar (Current Path)
                Constraint::Min(2),    // Main Body
                Constraint::Length(3), // Status Bar
            ]
            .as_ref(),
        )
        .split(f.size());

    // Top Bar
    let top_bar = Paragraph::new(app.current_path.to_string_lossy().into_owned())
        .block(
            Block::default()
                .title(" Path ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(t.primary)),
        )
        .style(Style::default().fg(t.foreground));
    f.render_widget(top_bar, chunks[0]);

    // Main Body Layout
    let main_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(
            [
                Constraint::Percentage(20), // Sidebar
                Constraint::Percentage(40), // File List
                Constraint::Percentage(40), // Preview
            ]
            .as_ref(),
        )
        .split(chunks[1]);

    // Sidebar
    let sidebar_content = if let Some(item) = app.files.get(app.selected_index) {
        let size_str = if item.is_dir() {
            "N/A".to_string()
        } else {
            format!("{} bytes", item.metadata.size)
        };

        let format_time = |t: Option<std::time::SystemTime>| -> String {
            t.map(|st| {
                let dt: chrono::DateTime<chrono::Local> = st.into();
                dt.format("%Y-%m-%d %H:%M:%S").to_string()
            })
            .unwrap_or_else(|| "Unknown".to_string())
        };

        // Convert u32 permissions to unix style rwxrwxrwx if on unix, else hex
        let perms_str = if cfg!(unix) {
            format!("{:04o}", item.metadata.permissions & 0o7777)
        } else {
            format!("{:?}", item.metadata.permissions)
        };

        vec![
            Line::from(Span::styled(
                "Name:",
                Style::default().fg(t.primary).add_modifier(Modifier::BOLD),
            )),
            Line::from(item.name.clone()),
            Line::from(""),
            Line::from(Span::styled(
                "Type:",
                Style::default().fg(t.primary).add_modifier(Modifier::BOLD),
            )),
            Line::from(if item.is_dir() { "Directory" } else { "File" }),
            Line::from(""),
            Line::from(Span::styled(
                "Size:",
                Style::default().fg(t.primary).add_modifier(Modifier::BOLD),
            )),
            Line::from(size_str),
            Line::from(""),
            Line::from(Span::styled(
                "Modified:",
                Style::default().fg(t.primary).add_modifier(Modifier::BOLD),
            )),
            Line::from(format_time(item.metadata.modified)),
            Line::from(""),
            Line::from(Span::styled(
                "Created:",
                Style::default().fg(t.primary).add_modifier(Modifier::BOLD),
            )),
            Line::from(format_time(item.metadata.created)),
            Line::from(""),
            Line::from(Span::styled(
                "Accessed:",
                Style::default().fg(t.primary).add_modifier(Modifier::BOLD),
            )),
            Line::from(format_time(item.metadata.accessed)),
            Line::from(""),
            Line::from(Span::styled(
                "Permissions:",
                Style::default().fg(t.primary).add_modifier(Modifier::BOLD),
            )),
            Line::from(perms_str),
        ]
    } else {
        vec![]
    };

    let sidebar = Paragraph::new(sidebar_content).block(
        Block::default()
            .title(" Sidebar ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(t.secondary)),
    );
    f.render_widget(sidebar, main_chunks[0]);

    // File List
    let items: Vec<ListItem> = app
        .files
        .iter()
        .enumerate()
        .map(|(i, file)| {
            let mut style = if file.is_dir() {
                Style::default().fg(t.primary)
            } else {
                Style::default().fg(t.foreground)
            };

            if i == app.selected_index {
                style = style.bg(t.highlight_bg).add_modifier(Modifier::BOLD);
            }

            let icon = if file.is_dir() {
                " " // Folder icon
            } else {
                if let Some(ext) = file.name.split('.').next_back() {
                    match ext.to_lowercase().as_str() {
                        "rs" => " ",                                            // Rust
                        "toml" | "ini" | "yml" | "yaml" => " ",                 // Config
                        "js" | "jsx" => " ",                                    // JS
                        "ts" | "tsx" => " ",                                    // TS
                        "py" => " ",                                            // Python
                        "md" => " ",                                            // Markdown
                        "json" => " ",                                          // JSON
                        "c" | "h" | "cpp" | "hpp" => " ",                       // C/C++
                        "go" => " ",                                            // Go
                        "zip" | "tar" | "gz" | "7z" => " ",                     // Archive
                        "png" | "jpg" | "jpeg" | "gif" | "svg" | "webp" => " ", // Image
                        "pdf" => " ",                                           // PDF
                        "txt" => " ",                                           // Text
                        "sh" | "bash" | "zsh" => " ",                           // Shell
                        "lock" => " ",                                          // Lockfile
                        _ => " ",                                               // Default file
                    }
                } else {
                    " " // Default file
                }
            };

            let git_tag = if let Some(status) = &file.git_status {
                let color = match status.as_str() {
                    "??" => t.secondary,                    // Untracked
                    " M" | "M " | "MM" | "AM" => t.warning, // Modified
                    "A " => t.accent,                       // Added
                    "D " | " D" => t.error,                 // Deleted
                    _ => t.primary,
                };
                Span::styled(
                    format!(" [{}] ", status),
                    Style::default().fg(color).add_modifier(Modifier::BOLD),
                )
            } else {
                Span::raw("")
            };

            let content = vec![
                Span::styled(icon.to_string(), style),
                git_tag,
                Span::styled(file.name.clone(), style),
            ];
            ListItem::new(Line::from(content))
        })
        .collect();

    let file_list = List::new(items)
        .block(
            Block::default()
                .title(" Files ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(t.primary)),
        )
        .highlight_style(
            Style::default()
                .bg(t.highlight_bg)
                .add_modifier(Modifier::BOLD),
        );

    f.render_widget(file_list, main_chunks[1]);

    // Preview Panel
    let preview_text = if let Some(content) = &app.preview_content {
        content.clone()
    } else if let Some(item) = app.files.get(app.selected_index) {
        if item.is_dir() {
            "Directory preview not available".to_string()
        } else {
            "No preview available".to_string()
        }
    } else {
        "".to_string()
    };

    let preview = Paragraph::new(preview_text)
        .block(
            Block::default()
                .title(" Preview ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(t.accent)),
        )
        .wrap(Wrap { trim: false });
    f.render_widget(preview, main_chunks[2]);

    // Status Bar
    let (status_title, status_text, status_color) = match app.mode {
        AppMode::Command => (" Command ", format!(":{}", app.input_buffer), t.secondary),
        AppMode::Search => (" Search ", format!("/{}", app.input_buffer), t.accent),
        AppMode::Normal => {
            if let Some(msg) = &app.error_msg {
                (" Error ", msg.clone(), t.error)
            } else {
                let mode_str = if app.dfir_mode {
                    "DFIR: ON"
                } else {
                    "DFIR: OFF"
                };
                let color = if app.dfir_mode { t.error } else { t.primary };
                (
                    " Status ",
                    format!(
                        "NORMAL | {} | j/k: down/up | l: open | h: back | :: cmd | :q!: quit",
                        mode_str
                    ),
                    color,
                )
            }
        }
        _ => ("", "".to_string(), t.foreground),
    };

    let status_bar = Paragraph::new(status_text)
        .block(
            Block::default()
                .title(status_title)
                .borders(Borders::ALL)
                .border_style(Style::default().fg(status_color)),
        )
        .style(Style::default().fg(status_color));
    f.render_widget(status_bar, chunks[2]);

    // Hash Popup Overlays
    if let Some(hashes) = &app.hash_popup {
        let popup_area = centered_rect(60, 40, f.size());
        f.render_widget(Clear, popup_area); // Clear background behind popup

        let hash_text = vec![
            Line::from(Span::styled(
                "CRYPTOGRAPHIC HASHES",
                Style::default().fg(t.error).add_modifier(Modifier::BOLD),
            )),
            Line::from(""),
            Line::from(vec![
                Span::styled("MD5:    ", Style::default().fg(t.primary)),
                Span::raw(&hashes.md5),
            ]),
            Line::from(vec![
                Span::styled("SHA1:   ", Style::default().fg(t.primary)),
                Span::raw(&hashes.sha1),
            ]),
            Line::from(vec![
                Span::styled("SHA256: ", Style::default().fg(t.primary)),
                Span::raw(&hashes.sha256),
            ]),
            Line::from(vec![
                Span::styled("SHA512: ", Style::default().fg(t.primary)),
                Span::raw(&hashes.sha512),
            ]),
            Line::from(vec![
                Span::styled("BLAKE3: ", Style::default().fg(t.primary)),
                Span::raw(&hashes.blake3),
            ]),
            Line::from(""),
            Line::from(Span::styled(
                "Press any key to dismiss...",
                Style::default().fg(t.secondary),
            )),
        ];

        let popup_block = Paragraph::new(hash_text)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(t.error)),
            )
            .alignment(Alignment::Left)
            .wrap(Wrap { trim: true });

        f.render_widget(popup_block, popup_area);
    }
}

fn draw_welcome_screen(f: &mut Frame, app: &mut App) {
    let t = &app.theme;

    let area = centered_rect(80, 80, f.size());
    f.render_widget(Clear, area); // clear background

    let text = vec![
        Line::from(Span::styled(
            "  ___ _      _   ___ _  _ ___ __  __ ",
            Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            " | __| |    /_\\ / __| || | __|  \\/  |",
            Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            " | _|| |__ / _ \\\\__ \\ __ | _|| |\\/| |",
            Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            " |_| |____/_/ \\_\\___/_||_|_| |_|  |_|",
            Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "CYBERPUNK DFIR EDITION",
            Style::default().fg(t.secondary),
        )),
        Line::from(""),
        Line::from(Span::styled("NORMAL MODE", Style::default().fg(t.primary))),
        Line::from(" j/k: Down/Up      g/G: Top/Bottom"),
        Line::from(" h/l: Back/Open    Ctrl+F: Fuzzy Finder"),
        Line::from(" R: Bulk Rename    t: View Tasks"),
        Line::from(" y/x/p: Copy/Cut/Paste"),
        Line::from(""),
        Line::from(Span::styled(
            "DFIR & FORENSICS",
            Style::default().fg(t.primary),
        )),
        Line::from(Span::styled(
            " :fmode - Toggle Evidence View",
            Style::default().fg(t.foreground),
        )),
        Line::from(Span::styled(
            " :f     - Generate File Hashes (MD5, SHA, BLAKE3)",
            Style::default().fg(t.foreground),
        )),
        Line::from(Span::styled(
            " :yara  - Run YARA scan",
            Style::default().fg(t.foreground),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "⚠️  WARNING: You must have 'vim' installed on your system",
            Style::default().fg(t.error).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            "   to open files smoothly. Please install it if missing.",
            Style::default().fg(t.error).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "💡 NOTE: A NerdFont is required for VSCode-style icons to display.",
            Style::default().fg(t.accent),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "Press any key to jack in...",
            Style::default()
                .fg(t.warning)
                .add_modifier(Modifier::RAPID_BLINK),
        )),
    ];

    let block = Paragraph::new(text)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(t.primary)),
        )
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true });

    f.render_widget(block, area);
}

/// Helper function to create a centered rect
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Percentage((100 - percent_y) / 2),
                Constraint::Percentage(percent_y),
                Constraint::Percentage((100 - percent_y) / 2),
            ]
            .as_ref(),
        )
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints(
            [
                Constraint::Percentage((100 - percent_x) / 2),
                Constraint::Percentage(percent_x),
                Constraint::Percentage((100 - percent_x) / 2),
            ]
            .as_ref(),
        )
        .split(popup_layout[1])[1]
}

fn draw_fuzzy_search(f: &mut Frame, app: &App) {
    let t = &app.theme;
    let size = f.size();

    let area = centered_rect(60, 60, size);

    let block = Block::default()
        .title(" Fuzzy Finder (Ctrl+F) ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(t.primary))
        .style(Style::default().bg(t.background));

    f.render_widget(Clear, area);

    let inner_area = block.inner(area);
    f.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Min(0),
                Constraint::Length(1),
                Constraint::Length(1),
            ]
            .as_ref(),
        )
        .split(inner_area);

    // Render results
    let mut items = Vec::new();
    for (i, path) in app.fuzzy_results.iter().enumerate() {
        let file_name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let parent_dir = path
            .parent()
            .unwrap_or(std::path::Path::new(""))
            .to_string_lossy()
            .into_owned();

        // Example format: filename (dir1/dir2)
        let display_str = if parent_dir.is_empty() {
            file_name
        } else {
            format!("{} ({})", file_name, parent_dir)
        };

        let style = if i == app.fuzzy_selected_index {
            Style::default().fg(t.background).bg(t.primary)
        } else {
            Style::default().fg(t.foreground)
        };
        items.push(ListItem::new(display_str).style(style));
    }

    let list = List::new(items);
    f.render_widget(list, chunks[0]);

    // Render separator
    f.render_widget(
        Block::default()
            .borders(Borders::TOP)
            .border_style(Style::default().fg(t.secondary)),
        chunks[1],
    );

    // Render input
    let query = format!("> {}█", app.fuzzy_query);
    let query_p = Paragraph::new(query).style(Style::default().fg(t.secondary));
    f.render_widget(query_p, chunks[2]);
}

fn draw_tasks(f: &mut Frame, app: &App) {
    let t = &app.theme;
    let size = f.size();

    let area = centered_rect(60, 60, size);

    let block = Block::default()
        .title(" Background Tasks (t to close) ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(t.primary))
        .style(Style::default().bg(t.background));

    f.render_widget(Clear, area);

    let inner_area = block.inner(area);
    f.render_widget(block, area);

    let progress = app.task_manager.progress.lock().unwrap();

    let mut items = Vec::new();
    if progress.is_empty() {
        items.push(ListItem::new("No background tasks running."));
    } else {
        for task in progress.iter().rev() {
            // Show newest first
            let action_str = match &task.action {
                flashfm_core::tasks::TaskAction::Copy { src, dest } => format!(
                    "Copying {:?} to {:?}",
                    src.file_name().unwrap_or_default(),
                    dest.file_name().unwrap_or_default()
                ),
                flashfm_core::tasks::TaskAction::Move { src, dest } => format!(
                    "Moving {:?} to {:?}",
                    src.file_name().unwrap_or_default(),
                    dest.file_name().unwrap_or_default()
                ),
                flashfm_core::tasks::TaskAction::Delete { target } => {
                    format!("Deleting {:?}", target.file_name().unwrap_or_default())
                }
            };

            let status_str = match &task.status {
                flashfm_core::tasks::TaskStatus::Queued => {
                    Span::styled("[QUEUED]", Style::default().fg(t.secondary))
                }
                flashfm_core::tasks::TaskStatus::Running => {
                    Span::styled("[RUNNING]", Style::default().fg(t.warning))
                }
                flashfm_core::tasks::TaskStatus::Completed => {
                    Span::styled("[COMPLETED]", Style::default().fg(t.accent))
                }
                flashfm_core::tasks::TaskStatus::Failed(e) => {
                    Span::styled(format!("[FAILED: {}]", e), Style::default().fg(t.error))
                }
            };

            items.push(ListItem::new(Line::from(vec![
                status_str,
                Span::raw(format!(" {}", action_str)),
            ])));
        }
    }

    let list = List::new(items);
    f.render_widget(list, inner_area);
}
