use anyhow::Result;
use clap::Parser;
use std::panic;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

/// FlashFM - A Lightning-Fast Open Source CLI File Manager
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Enable debug mode logging
    #[arg(short, long)]
    debug: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    // Determine global config dir
    let config_dir = dirs::config_dir()
        .map(|d| d.join("flashfm"))
        .unwrap_or_else(|| std::env::temp_dir().join("flashfm"));

    if !config_dir.exists() {
        let _ = std::fs::create_dir_all(&config_dir);
    }

    let subscriber = FmtSubscriber::builder()
        .with_max_level(if args.debug {
            Level::DEBUG
        } else {
            Level::INFO
        })
        // Log to a file to avoid messing up the TUI
        .with_writer(tracing_appender::rolling::never(config_dir, "flashfm.log"))
        .finish();

    let _ = tracing::subscriber::set_global_default(subscriber);

    // Set up panic hook to restore terminal
    panic::set_hook(Box::new(|panic_info| {
        let _ = crossterm::terminal::disable_raw_mode();
        let _ = crossterm::execute!(std::io::stdout(), crossterm::terminal::LeaveAlternateScreen);
        eprintln!("\nFlashFM encountered a fatal error:\n{}", panic_info);
    }));

    info!("Starting FlashFM");

    // Run the Terminal UI
    flashfm_tui::run().await?;

    Ok(())
}
