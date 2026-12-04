# Find Your Port

Desktop socket explorer for Windows (Tauri 1.x + Svelte 5). Lists every local TCP/UDP
socket — process, port, protocol, state, address, and a local security score — so you
can find what is holding a port and terminate it.

## Install

Download the latest installer from the [Releases](https://github.com/daiko-dev/FindYourPort/releases)
page:

| File | What it is |
| --- | --- |
| `Find Your Port Setup x64.msi` | Windows installer (recommended) |
| `find-your-port_0.1.0_x64-en-US.msi` | Windows MSI bundle |
| `Find Your Port.exe` | Portable executable |

Run the installer, then launch **Find Your Port** from the Start menu.

### Requirements

- Windows 10 or 11
- WebView2 Runtime (installed automatically by the Tauri bootstrap; if missing, install from
  [Microsoft](https://learn.microsoft.com/en-us/microsoft-edge/webview2/))

## Build from source

```bash
# Clone
git clone https://github.com/daiko-dev/FindYourPort.git
cd FindYourPort

# Install frontend dependencies
npm ci

# Type check
npm run check

# Build the Tauri binary
npm run build && npx tauri build

# The installer appears in src-tauri/target/release/bundle/
```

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

## License

MIT OR Apache-2.0
