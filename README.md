<div align="center">
  <h1> nmrs-tui 🦀 </h1>
  <strong>A fast, keyboard-first TUI for NetworkManager — built in Rust.</strong>

  <br>
  <br>
  <img src="https://img.shields.io/badge/status-BETA-orange?style=for-the-badge" alt="Status">
  <img src="https://img.shields.io/badge/license-GPL--3-blue?style=for-the-badge" alt="License">
  <img src="https://img.shields.io/badge/built%20with-Ratatui-red?style=for-the-badge" alt="Ratatui">
</div>

## Demo

https://github.com/user-attachments/assets/6c76c8fd-067d-4a42-aa27-a5884fcc42a8

---

`nmrs-tui` is a terminal user interface for [nmrs](https://github.com/cachebag/nmrs), inspired from [impala](https://github.com/pythops/impala).

## ✨ Features
- **Available Networks:** Real-time scanning and listing of WiFi networks.
- **Known Networks:** Easily manage and connect to your saved profiles.
- **Device Management:** View and control your network interfaces.
- **Customizable:** colors, borders, layout, and table widths are all configurable via a RON config file
- **Vim-like Keybindings:** Navigate your networks with Vim-like keybinds.

## 🚀 Installation

### Prerequisites
- [**NetworkManager**](https://wiki.archlinux.org/title/NetworkManager) must be installed and running.
- **Rust** if you are building from source.

### Arch linux
```sh
yay install nmrs-tui-bin # prebuilt binary
```

```sh
yay install nmrs-tui-bin # build from source
```

```sh
yay install nmrs-tui-git # build from the latest commit on main branch
```

### 📦 Cargo
```sh
cargo install nmrs-tui
```
The binary will be available at `~/.cargo/bin/nmrs-tui`.
Make sure `~/.cargo/bin` is on your `PATH`:
```sh
export PATH="$HOME/.cargo/bin:$PATH"
```

### Build from Source
```bash
git clone https://github.com/y2w8/nmrs-tui.git
cd nmrs-tui
cargo build --release
```
The binary will be available at `./target/release/nmrs-tui`.

## 🛠️ Debugging & Logs
If you encounter issues, `nmrs-tui` provides detailed logging. You can set the log level using the `NMRS_LOG` environment variable:
```bash
NMRS_LOG=trace nmrs-tui
```
Logs are stored in your cache directory `~/.cache/nmrs-tui/nmrs-tui.log`, fallback to cwd.

## 🤝 Contributing

Contributions are welcome! Whether it's a bug report, a new feature idea, or a pull request, feel free to open an issue or submit a PR.
