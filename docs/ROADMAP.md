# Roadmap

## 0.3.0 — Cross-platform foundation
- [x] Tauri 2 + React + TypeScript + Rust
- [x] Linux and Windows read-only disk discovery
- [x] Host architecture and best-effort firmware detection
- [x] Basic ISO9660 / El Torito inspection
- [x] Safety-first UI

## 0.4.0 — ISO intelligence
- [ ] Parse GPT/MBR metadata inside images where relevant
- [ ] Detect EFI System Partition images and hybrid ISO layouts
- [ ] Detect Windows install.wim/install.esd and WinPE/BCD files
- [ ] Detect Linux kernel/initramfs and distro metadata
- [ ] SHA-256 checksum and signature verification
- [ ] Architecture and Secure Boot evidence

## 0.5.0 — Boot profile engine
- [ ] Windows UEFI and Legacy BIOS profiles
- [ ] Distro-specific Linux profiles
- [ ] BSD profiles
- [ ] macOS compatibility assessment without bypassing Apple restrictions
- [ ] Explicit supported / conditional / unsupported matrix

## Later — Safe USB-less deployment
- [ ] User-selected staging location
- [ ] Boot entry integration with backup and rollback
- [ ] Recovery workflow
- [ ] VM test matrix and hardware test documentation
