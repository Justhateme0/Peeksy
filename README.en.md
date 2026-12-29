# Peeksy — English

<div align="center">

<img src="assets/peeksy-demo.gif" alt="Peeksy animated demo" width="900">

### Fast Windows search with a calm, glassy surface

[![Latest release](https://img.shields.io/github/v/release/Justhateme0/Peeksy?style=flat-square&color=ff8fb8)](https://github.com/Justhateme0/Peeksy/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-10%202004%2B-5b8cff?style=flat-square)](https://github.com/Justhateme0/Peeksy/releases/latest)
[![Rust](https://img.shields.io/badge/built%20with-Rust-DEA584?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)

[Русский](README.ru.md) · [English](README.en.md)

</div>

Peeksy is a standalone Windows launcher for searching apps, files, folders, and music from one keyboard shortcut. Its interface takes cues from Google Pixel and Material Design, with rounded corners, smooth open and close transitions, themes, and optional desktop blur.

## Features

- **Search applications, files, folders, and music** from one field
- **Open, reveal, copy, move, or drag results** without leaving the launcher
- **Preview music** through the Windows media stack
- **Find text on screen** with Windows OCR
- **Backdrop blur** with Off, Light, Medium, and Strong levels
- **Russian and English UI**, light and dark themes, and six accent palettes
- **Tray mode** with a global launch shortcut

## Shortcuts

| Action | Default shortcut |
| --- | --- |
| Open Peeksy | `Alt + Space` |
| Find on screen | `Ctrl + Shift + F` |
| Hide Peeksy | `Esc` |
| Refresh index | `F5` |
| Open result | `Enter` |
| Show result in its folder | `Shift + Enter` |

Every global shortcut can be changed in Settings. When another app already owns a combination, Peeksy keeps the working shortcut and lets you choose another.

## Download

Get the installer from [Releases](https://github.com/Justhateme0/Peeksy/releases/latest). Each release includes a per-user installer, a portable zip, and a source archive.

Peeksy targets Windows 10 version 2004 and newer on x64. Rust is not required for the installer or portable build.

## Privacy

The file index stays in memory. OCR frames are captured only when you use **Find on screen** and are never written to disk. Backdrop blur takes a single monitor sample when the launcher opens, keeps only a small blurred copy while the window is open, and discards it when Peeksy closes. Windows OCR uses the language packs already installed on the computer.

## Build from source

Install Rust stable, MSVC Build Tools, and a Windows SDK. Then run:

```powershell
cargo test --locked
cargo build --locked --release --target x86_64-pc-windows-msvc
```

To build the installer, install Inno Setup 6 and run `ISCC.exe setup.iss` from this directory.

## License and notices

Peeksy source is published without an additional project license. Bundled Google Sans subsets and Rust dependencies keep their original licenses. See [`assets/OFL.txt`](assets/OFL.txt) and [`assets/ThirdParty.txt`](assets/ThirdParty.txt).
