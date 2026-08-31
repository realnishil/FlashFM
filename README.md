# FlashFM

**FlashFM** is a lightning-fast, highly extensible, open-source terminal file manager written in Rust.
It combines the speed and ergonomics of Vim-style navigation with modern features like async tasks, fuzzy searching, live git status, and an embedded Lua plugin ecosystem.

---

## Features

- **Blazing Fast**: Written purely in Rust using `tokio` for async I/O.
- **Vim-Style Navigation**: First-class `j/k`, `h/l`, and `g/G` support.
- **Native Git Integration**: Instantly view `[M]`, `[A]`, and `[??]` git status tags. Press `d` to preview exact `git diff` changes directly in the UI.
- **Lightning Fuzzy Finder**: Press `Ctrl+F` to instantly fuzzy-search thousands of files with an in-memory cached search engine that perfectly respects your `.gitignore`.
- **Vim-Style Bulk Renaming**: Press `R` to dump the current directory into an embedded `vim` buffer. Edit the lines visually, save, and watch FlashFM instantly bulk-rename your files safely.
- **Asynchronous Task Queue**: Press `y` (copy) or `x` (cut), then `p` (paste). The heavy lifting is handled in the background, keeping the UI at 60 FPS. Monitor tasks with `t`.
- **Dynamic Previews**: Automatic Hex Dumps for binary files and SQLite schema extraction for `.sqlite`/`.db` files.
- **Lua Plugin Ecosystem**: FlashFM embeds a JIT-compiled Lua engine. Place scripts in `~/.config/flashfm/plugins/` to intercept keystrokes and extend the UI dynamically.
- **DFIR Forensics Mode**: Cyberpunk-themed mode for calculating MD5/SHA256 file hashes on the fly.

## Installation

Ensure you have Rust and Cargo installed, then run:

```bash
cargo install flashfm
```

*Note: You must have a NerdFont installed on your system for VSCode-style file icons to render correctly.*

## Quick Start

Simply run `flashfm` in your terminal:

```bash
flashfm
```

## Keybindings

### Global & Navigation
| Key | Action |
| --- | --- |
| `j` / `Down` | Move down |
| `k` / `Up` | Move up |
| `g` | Jump to top |
| `G` | Jump to bottom |
| `l` / `Enter` | Open directory or file |
| `h` / `Backspace` | Go to parent directory |
| `:` | Enter Command Mode |
| `/` | Enter Search Mode |
| `Ctrl+F` | Open Lightning Fuzzy Finder |
| `:q!` | Force quit |

### File Operations (Async)
| Key | Action |
| --- | --- |
| `y` | Yank (Copy) |
| `x` | Cut (Move) |
| `p` | Paste (Handled asynchronously in background) |
| `R` | Trigger Vim-Style Bulk Renaming on current directory |
| `t` | Open Background Tasks Monitor |

### Git Features
| Key | Action |
| --- | --- |
| `d` | View `git diff` for the currently selected file |

### DFIR Mode (Digital Forensics)
| Key / Command | Action |
| --- | --- |
| `:fmode` | Toggle DFIR Evidence Mode on/off |
| `:f` | Calculate Cryptographic Hashes (MD5, SHA1, SHA256, BLAKE3) for selected file |

## Plugin Ecosystem

FlashFM has an embedded Lua 5.4 engine. On startup, it automatically loads all `.lua` scripts found in:
- **macOS/Linux**: `~/.config/flashfm/plugins/`
- **Windows**: `AppData\Roaming\flashfm\plugins\`

### Example Plugin

```lua
-- ~/.config/flashfm/plugins/init.lua

function flashfm_on_event(event_name, data)
    if event_name == "app_started" then
        flashfm.notify("Welcome to FlashFM! Plugins loaded successfully.")
    end
    
    if event_name == "key_pressed" then
        if data == "Char('h')" then
            flashfm.notify("Lua intercepted your 'h' press!")
        end
    end
end
```

## License

MIT License.
