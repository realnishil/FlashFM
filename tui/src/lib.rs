pub mod app;
pub mod events;
pub mod theme;
pub mod ui;

use anyhow::Result;
use crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io;

pub async fn run() -> Result<()> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app and run it
    let mut app = app::App::new().await?;
    let res = run_app(&mut terminal, &mut app).await;

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("{:?}", err)
    }

    Ok(())
}

async fn run_app<B: ratatui::backend::Backend + std::io::Write>(
    terminal: &mut Terminal<B>,
    app: &mut app::App,
) -> Result<()> {
    loop {
        terminal.draw(|f| ui::draw(f, app))?;

        events::handle_events(app).await?;

        if let Some(path) = app.file_to_open.take() {
            // Restore terminal to run Vim
            crossterm::terminal::disable_raw_mode()?;
            crossterm::execute!(
                terminal.backend_mut(),
                crossterm::terminal::LeaveAlternateScreen,
                crossterm::event::DisableMouseCapture
            )?;

            // Run vim
            let _ = std::process::Command::new("vim").arg(&path).status();

            // Restore TUI mode
            crossterm::terminal::enable_raw_mode()?;
            crossterm::execute!(
                terminal.backend_mut(),
                crossterm::terminal::EnterAlternateScreen,
                crossterm::event::EnableMouseCapture
            )?;
            terminal.clear()?;
        }

        if app.bulk_rename_trigger {
            app.bulk_rename_trigger = false;
            if let Ok(temp_file) = flashfm_core::fs::prepare_bulk_rename(&app.files) {
                // Restore terminal to run Vim
                crossterm::terminal::disable_raw_mode()?;
                crossterm::execute!(
                    terminal.backend_mut(),
                    crossterm::terminal::LeaveAlternateScreen,
                    crossterm::event::DisableMouseCapture
                )?;

                // Run vim
                let _ = std::process::Command::new("vim").arg(&temp_file).status();

                // Restore TUI mode
                crossterm::terminal::enable_raw_mode()?;
                crossterm::execute!(
                    terminal.backend_mut(),
                    crossterm::terminal::EnterAlternateScreen,
                    crossterm::event::EnableMouseCapture
                )?;
                terminal.clear()?;

                // Apply renames
                match flashfm_core::fs::apply_bulk_rename(&app.files, &temp_file) {
                    Ok(count) => {
                        app.error_msg = Some(format!("Successfully renamed {} files", count));
                        app.refresh().await;
                    }
                    Err(e) => {
                        app.error_msg = Some(format!("Bulk rename failed: {}", e));
                    }
                }
            } else {
                app.error_msg = Some("Failed to prepare bulk rename file".to_string());
            }
        }

        if app.should_quit {
            return Ok(());
        }
    }
}
