use anyhow::Result;
use flashfm_core::fs::list_directory;
use flashfm_core::models::FileItem;
use std::path::PathBuf;

use crate::theme::Theme;

#[derive(PartialEq)]
pub enum AppMode {
    Normal,
    Command,
    Search,
    FuzzySearch,
    Tasks,
    Welcome,
}

pub struct App {
    pub current_path: PathBuf,
    pub files: Vec<FileItem>,
    pub selected_index: usize,
    pub should_quit: bool,
    pub error_msg: Option<String>,
    pub theme: Theme,
    pub mode: AppMode,
    pub input_buffer: String,
    pub preview_content: Option<String>,
    pub file_to_open: Option<std::path::PathBuf>,
    pub dfir_mode: bool,
    pub hash_popup: Option<flashfm_dfir::hashing::FileHashes>,
    pub bulk_rename_trigger: bool,
    pub fuzzy_query: String,
    pub fuzzy_results: Vec<std::path::PathBuf>,
    pub fuzzy_cache: Vec<std::path::PathBuf>,
    pub fuzzy_selected_index: usize,
    pub task_manager: flashfm_core::tasks::TaskManager,
    pub clipboard: Option<(std::path::PathBuf, bool)>, // (path, is_cut)
    pub plugin_engine: Option<flashfm_core::plugins::PluginEngine>,
}

impl App {
    pub async fn new() -> Result<Self> {
        let current_path = std::env::current_dir()?;
        let files = match list_directory(&current_path).await {
            Ok(f) => f,
            Err(_e) => {
                vec![]
            }
        };

        let mut app = Self {
            current_path,
            files: vec![], // Assigned below
            selected_index: 0,
            should_quit: false,
            error_msg: None,
            theme: Theme::cyberpunk(),
            mode: AppMode::Welcome, // Start with onboarding screen
            input_buffer: String::new(),
            preview_content: None,
            file_to_open: None,
            dfir_mode: false,
            hash_popup: None,
            bulk_rename_trigger: false,
            fuzzy_query: String::new(),
            fuzzy_results: Vec::new(),
            fuzzy_cache: Vec::new(),
            fuzzy_selected_index: 0,
            task_manager: flashfm_core::tasks::TaskManager::new(),
            clipboard: None,
            plugin_engine: None,
        };

        // Initialize plugins
        if let Ok(engine) = flashfm_core::plugins::PluginEngine::new() {
            let mut plugin_dir = std::env::current_dir().unwrap_or_default().join("plugins");

            // Try to use global config dir if available
            if let Some(config_dir) = dirs::config_dir() {
                plugin_dir = config_dir.join("flashfm").join("plugins");
            }

            if !plugin_dir.exists() {
                let _ = std::fs::create_dir_all(&plugin_dir);

                // Write a default init.lua
                let init_lua = plugin_dir.join("init.lua");
                let default_script = "-- FlashFM Plugins\n-- This script is automatically loaded when FlashFM starts.\n\nfunction flashfm_on_event(event_name, data)\n    if event_name == \"app_started\" then\n        flashfm.notify(\"Welcome to FlashFM! Plugins loaded successfully.\")\n    end\nend\n";
                let _ = std::fs::write(&init_lua, default_script);
            }
            engine.load_plugins(&plugin_dir);
            engine.trigger_event(
                "app_started",
                &std::env::current_dir()
                    .unwrap_or_default()
                    .to_string_lossy(),
            );
            app.plugin_engine = Some(engine);
        }

        app.set_files(files);
        app.update_preview();
        Ok(app)
    }

    pub fn set_files(&mut self, mut files: Vec<FileItem>) {
        if !self.dfir_mode {
            files.retain(|f| !f.is_hidden);
        }
        self.files = files;
    }

    pub async fn refresh(&mut self) {
        if let Ok(files) = list_directory(&self.current_path).await {
            self.set_files(files);
            self.selected_index = self.selected_index.min(self.files.len().saturating_sub(1));
            self.update_preview();
        }
    }

    pub fn quit(&mut self) {
        self.should_quit = true;
    }

    pub fn next(&mut self) {
        if !self.files.is_empty() {
            self.selected_index = (self.selected_index + 1).min(self.files.len() - 1);
            self.update_preview();
        }
    }

    pub fn previous(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
            self.update_preview();
        }
    }

    pub fn update_preview(&mut self) {
        if let Some(item) = self.files.get(self.selected_index) {
            if item.is_dir() {
                self.preview_content = Some("Directory".to_string());
            } else {
                // Use the advanced preview engine to generate hex, sqlite, or text previews
                match flashfm_core::preview::generate_preview(&item.path) {
                    Ok(content) => self.preview_content = Some(content),
                    Err(e) => {
                        // Fallback error message
                        self.preview_content = Some(format!("Preview unavailable: {}", e));
                    }
                }
            }
        } else {
            self.preview_content = None;
        }
    }

    pub async fn enter_dir(&mut self) -> Result<()> {
        if let Some(item) = self.files.get(self.selected_index) {
            if item.is_dir() {
                let new_path = item.path.clone();
                match list_directory(&new_path).await {
                    Ok(files) => {
                        self.current_path = new_path;
                        self.set_files(files);
                        self.selected_index = 0;
                        self.error_msg = None;
                        self.update_preview();
                    }
                    Err(e) => {
                        self.error_msg = Some(format!("Failed to read dir: {}", e));
                    }
                }
            } else {
                let ext = item.name.split('.').next_back().unwrap_or("").to_lowercase();
                let is_text_file = matches!(
                    ext.as_str(),
                    "txt"
                        | "md"
                        | "rs"
                        | "toml"
                        | "json"
                        | "js"
                        | "ts"
                        | "py"
                        | "c"
                        | "cpp"
                        | "h"
                        | "hpp"
                        | "go"
                        | "sh"
                        | "bash"
                        | "zsh"
                        | "yaml"
                        | "yml"
                        | "ini"
                        | "lock"
                        | "log"
                        | "csv"
                        | "xml"
                        | "html"
                        | "css"
                );

                if is_text_file {
                    // Open text/code files in Vim
                    self.file_to_open = Some(item.path.clone());
                } else {
                    // Open binary/document files (pdf, jpg, docx, etc) in system default app
                    if let Err(e) = open::that(&item.path) {
                        self.error_msg = Some(format!("Failed to open file: {}", e));
                    }
                }
            }
        }
        Ok(())
    }

    pub async fn go_up(&mut self) -> Result<()> {
        if let Some(parent) = self.current_path.parent().map(|p| p.to_path_buf()) {
            match list_directory(&parent).await {
                Ok(files) => {
                    self.current_path = parent;
                    self.set_files(files);
                    self.selected_index = 0;
                    self.error_msg = None;
                    self.update_preview();
                }
                Err(e) => {
                    self.error_msg = Some(format!("Failed to read parent dir: {}", e));
                }
            }
        }
        Ok(())
    }
}
