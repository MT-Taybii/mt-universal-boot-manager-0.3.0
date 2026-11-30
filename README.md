# MT Universal Boot Manager 0.3.0

Cross-platform desktop application foundation for inspecting ISO images and reporting local storage/firmware information.

## Current status

- React + TypeScript UI inside Tauri 2.
- Rust backend.
- Linux disk discovery using `lsblk` (read-only).
- Windows disk discovery using PowerShell `Get-Disk` (read-only).
- macOS host identification and a placeholder disk listing adapter.
- Best-effort firmware detection.
- Basic ISO9660 / El Torito descriptor inspection.
- No partition writes, formatting, bootloader installation, BCD edits, or boot configuration changes.

**This is a development foundation, not yet a bootable installer manager.** ISO detection is preliminary and must not be treated as a boot guarantee.

## Requirements

- Node.js 20+
- Rust stable toolchain
- Tauri 2 platform prerequisites

### Arch Linux prerequisites

```bash
sudo pacman -S --needed base-devel webkit2gtk-4.1 gtk3 librsvg patchelf
```

Install Node.js/npm and Rust/Cargo if not already installed:

```bash
sudo pacman -S --needed nodejs npm rust
```

### Run on Arch Linux

```bash
npm install
npm run tauri dev
```

### Build Linux packages

```bash
npm run tauri build
```

Output packages are created under `src-tauri/target/release/bundle/`.

## Cross-platform builds

Build on each target OS for best reliability:

- Windows: install Microsoft C++ Build Tools and WebView2 Runtime, then `npm install` and `npm run tauri build`.
- Linux: install the distro's Tauri prerequisites, then build.
- macOS: install Xcode Command Line Tools, then build on macOS.

A single source codebase is shared. Native installers/binaries are generated separately for Windows, Linux and macOS. macOS ISO installation/boot behavior is hardware- and policy-dependent.

## Safety policy

This version is read-only. Do not add raw disk writes or bootloader changes without:
1. explicit user confirmation,
2. target-disk identity confirmation,
3. backup and rollback design,
4. test coverage in virtual machines and on spare hardware.
