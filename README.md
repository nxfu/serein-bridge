<div align="center">
  <img src="assets/readme-logo.jpg" alt="Serein Bridge" width="128" />

  <h1>Serein Bridge</h1>

  <p>
    A lightweight multi-provider music bridge companion app for
    <strong>BitChord</strong>, <strong>Mochy Music</strong>, and <strong>LastWave</strong>.
  </p>

  <p>
    <a href="https://github.com/nxfu/serein-bridge/releases/latest">
      <strong>Download</strong>
    </a>
    &nbsp;&middot;&nbsp;
    <a href="CHANGELOG.md">Changelog</a>
    &nbsp;&middot;&nbsp;
    <a href="https://github.com/nxfu/serein-bridge/issues">Report a Bug</a>
    &nbsp;&middot;&nbsp;
    <a href="SECURITY.md">Security</a>
  </p>

  <p>
    <a href="https://github.com/nxfu/serein-bridge/stargazers"><img src="https://serein.gaury.dev/badges/stars.svg" alt="Serein Bridge GitHub stars" /></a>
    <a href="https://github.com/nxfu/serein-bridge/releases"><img src="https://serein.gaury.dev/badges/downloads.svg" alt="Serein Bridge app downloads" /></a>
    <a href="https://discord.gg/FqjV6GjFse"><img src="https://serein.gaury.dev/badges/discord.svg" alt="Serein Discord members" /></a>
    <a href="https://serein.gaury.dev/#activity"><img src="https://serein.gaury.dev/badges/users.svg" alt="Hosted Serein linked users" /></a>
    <a href="https://serein.gaury.dev/#activity"><img src="https://serein.gaury.dev/badges/streams.svg" alt="Hosted Serein successful stream requests" /></a>
  </p>
</div>

---

## Overview

**Serein Bridge** connects your existing music subscriptions behind clean, local HTTP addon endpoints for compatible clients — with no built-in audio player so the app stays small, fast, and low-memory.

## Features

- **Multi-provider support:** Connect **Tidal**, **Deezer**, **Qobuz**, **Amazon Music**, and **Apple Music** using your own active accounts.
- **Compatible clients:** Dedicated addon manifest links for **BitChord**, **Mochy Music**, and **LastWave**.
- **Local & optional LAN bridge:** Runs on loopback (`127.0.0.1:6767`) by default with optional LAN sharing, health checks, and idle auto-stop.
- **Addon manifest controls:** Configurable toggles for downloads, lossless validation, and BitChord client authentication.
- **Live activity & diagnostics:** Monitor requests, bandwidth, active streams, and resolved stream logs from a compact dashboard.
- **Cache management:** LRU audio cache with configurable size limits and automatic cleanup.
- **Encrypted backups:** Export and restore your bridge settings and sessions with password-protected `.seri` backups.
- **Low-memory footprint:** Built without a bundled audio playback engine; Linux includes a lightweight background daemon and tray helper, and Android isolates the bridge backend in its own process.

## Screenshots

### Desktop

| Home | Bridge |
| :---: | :---: |
| ![Home](assets/screenshots/home.jpg) | ![Bridge](assets/screenshots/bridge.jpg) |

| Services | Settings |
| :---: | :---: |
| ![Services](assets/screenshots/services.jpg) | ![Settings](assets/screenshots/settings.jpg) |

### Mobile

| Home | Bridge | Services | Settings |
| :---: | :---: | :---: | :---: |
| ![Mobile Home](assets/screenshots/mobile-home.jpg) | ![Mobile Bridge](assets/screenshots/mobile-bridge.jpg) | ![Mobile Services](assets/screenshots/mobile-services.jpg) | ![Mobile Settings](assets/screenshots/mobile-settings.jpg) |

## Downloads

Download precompiled builds from the [**Releases**](https://github.com/nxfu/serein-bridge/releases) page.

- [**Latest Release**](https://github.com/nxfu/serein-bridge/releases/latest)
- [**All Releases & Pre-releases**](https://github.com/nxfu/serein-bridge/releases)

### Supported Platforms

| Platform | Package / Format | Requirements |
| --- | --- | --- |
| **Android** | `Serein-Bridge-<version>-android-<abi>.apk` (`arm64-v8a`, `armeabi-v7a`, `x86_64`) | Android 8.0+ (API 26+) |
| **Linux (x86_64)** | `.AppImage`, `.deb`, `.rpm`, `.pkg.tar.zst` | 64-bit Linux with GTK 3 |
| **Windows (x64)** | `-windows-x64-setup.exe`, `-windows-x64-portable.zip` | Windows 10 / 11 (64-bit) |
| **macOS (Universal)** | `-macos-universal.dmg` | Apple Silicon or Intel macOS |
| **iOS (ARM64)** | Unsigned `.ipa` *(for sideloading)* | AltStore, SideStore, or TrollStore |

### Verifying Downloads

Every release includes a `SHA256SUMS.txt` file (and `SHA256SUMS.txt.asc` when GPG-signed).

```bash
# Linux / macOS
sha256sum -c SHA256SUMS.txt --ignore-missing
```

```powershell
# Windows (PowerShell)
Get-FileHash .\Serein-Bridge-*-windows-x64-setup.exe -Algorithm SHA256
```

## Installation

- **Android:** Choose the APK matching your device ABI (most modern phones use `arm64-v8a`) and install it. Enable "Install unknown apps" if prompted.
- **Linux:**
  - **AppImage:** `chmod +x Serein-Bridge-*.AppImage && ./Serein-Bridge-*.AppImage`
  - **Debian / Ubuntu:** `sudo apt install ./Serein-Bridge-*-linux-x86_64.deb`
  - **Fedora / openSUSE:** `sudo dnf install ./Serein-Bridge-*-linux-x86_64.rpm`
  - **Arch Linux:** `sudo pacman -U ./Serein-Bridge-*-linux-x86_64.pkg.tar.zst`
- **Windows:** Run the `-setup.exe` installer, or extract `-portable.zip` anywhere and launch `serein_bridge.exe`.
- **macOS:** Open the `.dmg` and drag **Serein Bridge** to **Applications**.
- **iOS:** Sideload the `.ipa` using your preferred signing tool (e.g., AltStore, SideStore, or TrollStore).

## Release Channels

| Channel | Description |
| --- | --- |
| **Stable** | Recommended builds for everyday use |
| **Beta** | Public pre-releases starting from `v0.1.0-beta.1` |

## Reporting Bugs & Getting Support

- Search existing [Issues](https://github.com/nxfu/serein-bridge/issues) before opening a new one.
- Use the **Bug Report** or **Feature Request** templates when submitting an issue.
- For security vulnerabilities, please follow [`SECURITY.md`](SECURITY.md) instead of filing a public issue.
- See [`SUPPORT.md`](SUPPORT.md) for troubleshooting tips and what details to include.

> **Never post** account tokens, ARLs, passwords, `.seri` backup files, or unsanitized logs in public issues.

## Disclaimer

Serein Bridge does not host or distribute any copyrighted music. Users connect their own active streaming subscriptions and are responsible for complying with all applicable laws and service terms.

## Copyright

Copyright &copy; 2026 nxfu. All rights reserved.

Official builds of **Serein Bridge** are distributed exclusively through this repository. Redistribution or modification without permission is not permitted.
