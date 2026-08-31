use mlua::{Function, Lua, Result};
use std::path::Path;
use std::sync::{Arc, Mutex};

pub struct PluginEngine {
    lua: Lua,
    pub messages: Arc<Mutex<Vec<String>>>,
}

impl PluginEngine {
    pub fn new() -> Result<Self> {
        let lua = Lua::new();
        let messages = Arc::new(Mutex::new(Vec::new()));

        // Initialize Lua inside a block to drop the globals reference before returning
        {
            let globals = lua.globals();
            let flashfm_table = lua.create_table()?;

            // flashfm.notify(msg)
            let messages_clone = Arc::clone(&messages);
            let notify = lua.create_function(move |_, msg: String| {
                let mut q = messages_clone.lock().unwrap();
                q.push(msg);
                Ok(())
            })?;
            flashfm_table.set("notify", notify)?;

            globals.set("flashfm", flashfm_table)?;
        }

        Ok(Self { lua, messages })
    }

    pub fn load_plugins<P: AsRef<Path>>(&self, plugin_dir: P) {
        if let Ok(entries) = std::fs::read_dir(plugin_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() && path.extension().is_some_and(|ext| ext == "lua") {
                    if let Ok(script) = std::fs::read_to_string(&path) {
                        if let Err(e) = self.lua.load(&script).exec() {
                            let mut q = self.messages.lock().unwrap();
                            q.push(format!(
                                "Error loading {:?}: {}",
                                path.file_name().unwrap_or_default(),
                                e
                            ));
                        }
                    }
                }
            }
        }
    }

    pub fn trigger_event(&self, event_name: &str, data: &str) {
        let globals = self.lua.globals();
        if let Ok(func) = globals.get::<_, Function>("flashfm_on_event") {
            if let Err(e) = func.call::<_, ()>((event_name, data)) {
                let mut q = self.messages.lock().unwrap();
                q.push(format!("Event hook error: {}", e));
            }
        }
    }
}
