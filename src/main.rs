use anyhow::{Context, Result, bail};
use std::env;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn main() -> Result<()> {
    // 1. Determine configuration file path
    // File Path: $HOME/.config/unipick/unicode-chars.txt
    let home_dir = env::var("HOME").context("Failed to get HOME environment variable")?;
    let config_path = PathBuf::from(home_dir).join(".config/unipick/unicode-chars.txt");

    // The program must check if the file exists. If it does not, it should exit gracefully (return Err)
    if !config_path.exists() {
        bail!(
            "Configuration file not found at: {}\nPlease ensure the file exists and follows the format: [Character] [Description]",
            config_path.display()
        );
    }

    // 2. Read the entire contents of the character list file into memory
    let content = fs::read_to_string(&config_path).context(format!(
        "Failed to read configuration file: {}",
        config_path.display()
    ))?;

    // 3. Execute the rofi command in dmenu mode
    // Suggested rofi command: rofi -dmenu -i -p "unipick"
    let mut rofi_child = Command::new("rofi")
        .args([
            "-dmenu",
            "-i",
            "-p",
            "unipick",
            "-theme-str",
            "window {width: 20em;} listview {lines: 6;}",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .context("Failed to execute rofi command. Please make sure rofi is installed.")?;

    // Pipe the file contents to its standard input
    if let Some(mut stdin) = rofi_child.stdin.take() {
        stdin
            .write_all(content.as_bytes())
            .context("Failed to write data to rofi stdin")?;
    }

    // Capture the selected line output by rofi
    let output = rofi_child
        .wait_with_output()
        .context("Failed to wait for rofi process")?;

    // If rofi exits with non-zero (e.g. user cancelled with Esc), just exit successfully.
    if !output.status.success() {
        return Ok(());
    }

    let selected_line = String::from_utf8_lossy(&output.stdout);
    let trimmed_line = selected_line.trim();

    // If a selection was made (i.e., rofi output is not empty)
    if trimmed_line.is_empty() {
        return Ok(());
    }

    // Extract only the very first character from the selected output line
    let first_char = match trimmed_line.chars().next() {
        Some(c) => c,
        None => return Ok(()),
    };

    // 4. Execute the wtype command
    // We use wtype to simulate keystrokes for the selected character.
    // This allows the character to be typed directly into the active window.
    let status = Command::new("wtype")
        .arg(first_char.to_string())
        .status()
        .context("Failed to execute wtype command. Please make sure wtype is installed.")?;

    if !status.success() {
        bail!("wtype command exited with error status: {}", status);
    }

    Ok(())
}
