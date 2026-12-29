# Peeksy

<div align="center">

<img src="assets/peeksy-demo.gif" alt="Peeksy animated demo" width="900">

### Native Windows search with a calm, glassy surface

[![Latest release](https://img.shields.io/github/v/release/Justhateme0/Peeksy?style=flat-square&color=ff8fb8)](https://github.com/Justhateme0/Peeksy/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-10%202004%2B-5b8cff?style=flat-square)](https://github.com/Justhateme0/Peeksy/releases/latest)
[![Rust](https://img.shields.io/badge/built%20with-Rust-DEA584?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)

[Русский](README.ru.md) · [English](README.en.md)

</div>

Peeksy is a fast launcher for Windows that searches applications, files, folders, and music from one keyboard shortcut. It is designed as a small standalone desktop utility with a Google Pixel-inspired Material surface, rounded corners, animated transitions, themes, and optional backdrop blur.

## What it does

- **Search apps, files, folders, and music** from one field
- **Open, reveal, copy, drag, or move** results without leaving the launcher
- **Preview music** through the Windows media stack
- **Find text on screen** with Windows OCR
- **Use a translucent blurred backdrop** with Off, Light, Medium, and Strong levels
- **Switch Russian and English UI**, light and dark themes, and six accent palettes
- **Stay in the tray** and open with a global shortcut

## Shortcuts

| Action | Default shortcut |
| --- | --- |
| Open Peeksy | `Alt + Space` |
| Find on screen | `Ctrl + Shift + F` |
| Hide Peeksy | `Esc` |
| Refresh index | `F5` |
| Open result | `Enter` |
| Show result in its folder | `Shift + Enter` |

Every global shortcut can be changed in Settings. If a shortcut is already taken by another app, Peeksy keeps the current one and lets you choose another.

## Download

Download the latest installer from [Releases](https://github.com/Justhateme0/Peeksy/releases/latest). The release includes:

- `Peeksy-Setup-<version>-x64.exe` for a per-user installation
- `Peeksy-Portable-<version>-x64.zip` for a portable copy
- `Peeksy-Source-<version>.zip` with the complete Rust source

Peeksy targets Windows 10 version 2004 and newer on x64. No Rust installation is needed for the installer or portable build.

## Privacy

The file index stays in memory. Screen OCR frames are captured only when you use **Find on screen** and are not written to disk. Backdrop blur takes a single monitor sample when the launcher opens, keeps only a reduced blurred copy while the window is open, and discards it when Peeksy closes. Windows OCR uses the language packs already installed on the computer.

## Build from source

Install Rust stable, MSVC Build Tools, and a Windows SDK. Then run:

```powershell
cargo test --locked
cargo build --locked --release --target x86_64-pc-windows-msvc
```

To build the installer, install Inno Setup 6 and run `ISCC.exe setup.iss` from this directory.

## License and notices

Peeksy source is published without an additional project license. The bundled Google Sans subsets and Rust dependencies keep their original licenses. See [`assets/OFL.txt`](assets/OFL.txt) and [`assets/ThirdParty.txt`](assets/ThirdParty.txt).
