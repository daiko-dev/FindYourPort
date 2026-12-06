# Find Your Port

Desktop socket explorer for Windows (Tauri 1.x + Svelte 5). Lists every local TCP/UDP
socket — process, port, protocol, state, address, and a local security score — so you
can find what is holding a port and terminate it.

<picture align="center">
  <source media="(prefers-color-scheme: dark)" srcset="assets/readme-hero.png">
  <img src="assets/readme-hero.png" alt="Find Your Port desktop app showing the live socket table" width="100%">
</picture>

## Install

Download the latest release from the [Releases](https://github.com/daiko-dev/FindYourPort/releases)
page:

| File | What it is | Platform |
| --- | --- | --- |
| `Find Your Port Setup x64.msi` | Windows installer (recommended) | Windows |
| `find-your-port_0.1.0_x64-en-US.msi` | Windows MSI bundle | Windows |
| `Find Your Port.exe` | Portable executable | Windows |
| `find-your-port_0.1.0_amd64.deb` | Debian/Ubuntu package | Linux |
| `find-your-port-0.1.0-x86_64.AppImage` | Portable AppImage | Linux |

Run the installer (or launch the portable `.exe`), then open **Find Your Port** from the Start menu.

### Requirements

- Windows 10 or 11
- WebView2 Runtime (installed by the Tauri bootstrap; if missing, install from
  [Microsoft](https://learn.microsoft.com/en-us/microsoft-edge/webview2/))

## What it shows

- **Listening** — sockets waiting for connections (the ones that block a port)
- **Active** — established connections
- **Exposed / Flagged / Elevated** — local security heuristics (LAN-bound listeners,
  suspicious binary paths, admin/protected processes)
- **Security drawer** — what each level means, all computed offline (no network calls)
- **Kill / Pin / Allowlist** — terminate a process, pin a port, or trust a binary

## Tech stack

- Tauri 1.x (Rust backend)
- Svelte 5 (runes) + Vite + Tailwind CSS v4
- TypeScript

## Brand

Built from the **Find Your Port brand kit** (Direction B — Geometric Port Socket):
obsidian slate background, off-white text, emerald live accent, amber alert, crimson kill.

## License

MIT OR Apache-2.0
