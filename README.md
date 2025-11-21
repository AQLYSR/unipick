# unipick (Abandoned)

**Status:** 🛑 **ABANDONED**

`unipick` is a high-performance, command-line Unicode character selection utility written in Rust, optimized for Wayland (Hyprland).

## 💀 Why is this abandoned?

**TL;DR:** I reinvented the wheel because I didn't read the manual.

I built this tool to replicate the experience of Japanese IMEs (like Mozq) for inserting Unicode characters. I wanted a quick popup menu where I could type a description (e.g., "star") and immediately insert the character (★) into my active window.

I spent time architecting this in Rust, handling process piping between `rofi`/`fuzzel` and `wtype` to ensure seamless Wayland integration.

**The Irony:**
I use **Fcitx5** as my input method. After completing the core logic for `unipick`, I discovered that Fcitx5 has this exact feature built-in.
Pressing `Ctrl + Shift + Alt + U` opens a Unicode selection menu that does exactly what this tool does, but better.

I am archiving this code as a reference for:
1.  How to pipe data between processes in Rust.
2.  How to create a custom selector popup using `rofi` or `fuzzel` in dmenu mode.
3.  How to simulate keystrokes on Wayland using `wtype`.

## 🛠️ Technical Overview

`unipick` is a bridge between a text file, a menu launcher, and a keyboard simulator.

1.  **Reads** a custom database of characters from `~/.config/unipick/unicode-chars.txt`.
2.  **Pipes** this list into `rofi` (running in dmenu mode) or `fuzzel` to show a selection menu.
3.  **Captures** the user's selection.
4.  **Types** the character into the active window using `wtype` (Wayland Virtual Keyboard protocol).

## 📦 Dependencies

If you really want to run this:

*   **Rust** (latest stable)
*   **wtype** (for simulating keystrokes)
*   **rofi** or **fuzzel** (for the menu interface)
*   **wl-clipboard** (originally used for clipboard support)

## 🚀 Usage

1.  **Configuration**:
    Create `~/.config/unipick/unicode-chars.txt`:
    ```text
    λ U+03BB GREEK SMALL LETTER LAMBDA
    ★ U+2605 BLACK STAR
    ♫ U+266B BEAMED EIGHTH NOTES
    ```

2.  **Build & Run**:
    ```bash
    cargo run --release
    ```

3.  **Hyprland Integration**:
    ```ini
    bind = CTRL, backslash, exec, /path/to/unipick
    ```
