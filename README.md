# Calamity Launcher

> ⚠️ **Project Status: Archived / Discontinued**
> This project is no longer maintained and will not receive future updates. You are free to fork, modify, and use this code in your own projects, provided that proper credit is given to the original author (**KiviAraga**).

A custom system application launcher for **Linux**, styled after the **Terraria** main menu featuring the **DieWithASmile** mod aesthetic. Built with **Rust** and tested on **Manjaro KDE Plasma**.

## Features
*   Launch installed desktop applications and system settings through a Terraria-inspired UI.
*   Visual styling based on the **DieWithASmile** mod theme.
*   Fast startup and low memory footprint powered by Rust.

## Installation & Build

### Prerequisites (Arch / Manjaro)
Ensure you have the base development tools and Rust toolchain installed:
```bash
sudo pacman -S --needed base-devel rust git
```

### Quick Install via Script
```bash
git clone https://github.com
cd calamity-launcher
chmod +x install.sh
./install.sh
```

### Manual Build via Cargo
```bash
git clone https://github.com
cd calamity-launcher
cargo build --release
```
The compiled binary will be located in `target/release/`.

## KDE Plasma Shortcut Setup
To trigger the launcher using a global hotkey:
1. Open **System Settings** $\rightarrow$ **Keyboard** $\rightarrow$ **Shortcuts**.
2. Click **Add New** $\rightarrow$ **Command or Script...** and enter the path to your compiled `calamity-launcher` binary.
3. Assign your preferred key combination (e.g., `Alt + Space`).

## License & Credits

The source code is licensed under the **MIT License** — see the [LICENSE](LICENSE) file for details. You may freely edit and redistribute this software as long as original authorship (**KiviAraga**) is credited.

*Visual and audio assets inside the `assets` directory are used for fan/non-commercial customization purposes and belong to their respective owners (Re-Logic and the creators of the DieWithASmile mod).*
