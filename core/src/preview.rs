use anyhow::{Context, Result};
use rusqlite::Connection;
use std::fs::File;
use std::io::Read;
use std::path::Path;

pub fn generate_preview(path: &Path) -> Result<String> {
    // 1. Handle SQLite databases
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();
    if ext == "db" || ext == "sqlite" || ext == "sqlite3" {
        return generate_sqlite_preview(path);
    }

    // 2. Read first 2048 bytes to determine binary vs text
    let mut file = File::open(path)?;
    let mut buffer = [0u8; 2048];
    let bytes_read = file.read(&mut buffer)?;

    if bytes_read == 0 {
        return Ok("Empty file".to_string());
    }

    let content = &buffer[..bytes_read];

    // Simple heuristic: if it contains null bytes, it's likely binary
    let is_binary = content.contains(&0);

    if is_binary {
        // Generate Hex Dump
        Ok(generate_hex_dump(content))
    } else {
        // Return as Text (lossy to prevent UTF-8 crashes on weird chars)
        Ok(String::from_utf8_lossy(content).into_owned())
    }
}

fn generate_sqlite_preview(path: &Path) -> Result<String> {
    let conn = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .context("Failed to open SQLite database")?;

    let mut stmt =
        conn.prepare("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name;")?;
    let table_names: Vec<String> = stmt
        .query_map([], |row| row.get(0))?
        .filter_map(Result::ok)
        .collect();

    if table_names.is_empty() {
        return Ok("SQLite Database\n\nNo tables found.".to_string());
    }

    let mut output = format!("SQLite Database\nTables ({}):\n\n", table_names.len());

    // Print up to 10 tables and their schemas
    for name in table_names.iter().take(10) {
        output.push_str(&format!("▶ {}\n", name));

        let mut pragma_stmt = conn.prepare(&format!("PRAGMA table_info('{}')", name))?;
        let columns: Vec<String> = pragma_stmt
            .query_map([], |row| {
                let col_name: String = row.get(1)?;
                let col_type: String = row.get(2)?;
                Ok(format!("    - {} ({})", col_name, col_type))
            })?
            .filter_map(Result::ok)
            .collect();

        for col in columns {
            output.push_str(&format!("{}\n", col));
        }
        output.push('\n');
    }

    if table_names.len() > 10 {
        output.push_str(&format!("... and {} more tables\n", table_names.len() - 10));
    }

    Ok(output)
}

fn generate_hex_dump(data: &[u8]) -> String {
    let mut output = String::with_capacity(data.len() * 4);

    for (i, chunk) in data.chunks(16).enumerate() {
        // Offset
        output.push_str(&format!("{:08X}  ", i * 16));

        // Hex bytes
        for (j, &byte) in chunk.iter().enumerate() {
            output.push_str(&format!("{:02X} ", byte));
            if j == 7 {
                output.push(' ');
            }
        }

        // Padding for incomplete lines
        if chunk.len() < 16 {
            let missing = 16 - chunk.len();
            for _ in 0..missing {
                output.push_str("   ");
            }
            if chunk.len() <= 7 {
                output.push(' ');
            }
        }

        output.push_str(" |");

        // ASCII representation
        for &byte in chunk {
            if (32..=126).contains(&byte) {
                output.push(byte as char);
            } else {
                output.push('.');
            }
        }
        output.push_str("|\n");
    }

    output
}
