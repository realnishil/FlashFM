use anyhow::{Context, Result};
use std::path::Path;
use yara::Compiler;

pub fn scan_file<P: AsRef<Path>>(path: P) -> Result<Vec<String>> {
    // For now, we compile a dummy rule that detects the word "password"
    // In a real implementation, we would load rules from a directory.
    let rule = r#"
        rule Detect_Password {
            strings:
                $a = "password" nocase
            condition:
                $a
        }
    "#;

    let compiler = Compiler::new()?;
    let compiler = compiler
        .add_rules_str(rule)
        .context("Failed to add YARA rules")?;
    let rules = compiler
        .compile_rules()
        .context("Failed to compile YARA rules")?;

    let mut matches = Vec::new();
    let scan_results = rules.scan_file(path, 10).context("Failed to scan file")?;

    for m in scan_results {
        matches.push(m.identifier.to_string());
    }

    Ok(matches)
}
