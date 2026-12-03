# Find Your Port — Implementation Plan

## Goal Description
Build **Find Your Port**, a lightweight, cross-platform desktop utility (Windows & Linux) built with **Rust + Tauri v2 + Svelte 5 (TypeScript, Vite, Tailwind CSS)** that lets developers and power users inspect open network ports and active connections, identify the owning application (with real icons and project/command context), flag suspicious activity offline via Security Mode, monitor pinned ports in a floating Compact Mode, and terminate blocking processes in one click.

### Confirmed Architecture & Product Decisions
- **Stack:** Rust backend + Tauri v2 + Svelte 5 + TypeScript + Vite + Tailwind CSS (v4).
- **Network Scope:** Default view shows `LISTEN` (TCP) and bound `UDP` sockets; secondary tab/filter shows active connections (`ESTABLISHED`, etc.).
- **Permissions:** Runs unprivileged by default; requests elevation on demand (UAC `ShellExecuteExW` `"runas"` on Windows, `pkexec` on Linux) only when terminating a protected/elevated process.
- **Security Mode:** 100% local, offline heuristic engine (no external API calls, no online CRL/OCSP checks).
- **Tray & Compact Mode:** System tray icon with best-effort global shortcut + `single-instance` wakeup; main WebView destroys when hidden to tray (~5–15 MB idle RAM); floating `always-on-top` Compact Mode window for pinned/watched ports.
- **Process Context:** Real app icon + executable name + parsed command-line / working directory context (e.g., `node — vite (mi-proyecto)`), with optional grouping by application.

---

## User Review Required

> [!IMPORTANT]
> **Target Project Directory:** Since no workspace is currently open, implementation will create a new project directory at `C:\Users\PhamUser\.gemini\antigravity\scratch\find-your-port`.

> [!WARNING]
> **Linux Wayland & Transparent Floating Windows:** Under Linux Wayland + WebKitGTK, `always-on-top` and frameless transparent windows (used for Compact Mode) have compositor-dependent behavior, and global keyboard shortcuts (`tauri-plugin-global-shortcut`) only work reliably on X11. To ensure reliability:
> - Compact Mode uses a solid dark window (`decorations: false`, `transparent: false` on Linux) with `alwaysOnTop: true`.
> - Global shortcut registration is best-effort; `tauri-plugin-single-instance` is included so Wayland users can bind a WM shortcut to launch the binary and open/focus the main window.

---

## Architecture & File Layout

```mermaid
flowchart LR
    UI["Svelte 5 UI (index.html & compact.html)"] <-->|"Tauri IPC Commands & Events"| Core["Rust Core (Tauri v2)"]
    Core --> Net["Network Scanner (Win32 IP Helper / /proc/net)"]
    Core --> Proc["Process & Context Inspector (sysinfo + OS APIs)"]
    Core --> Icons["Icon Extractor & LRU Cache (STA Win32 / XDG)"]
    Core --> Sec["Offline Security Heuristics (Cached)"]
    Core --> Killer["Process Terminator (TOCTOU-Safe + UAC/pkexec)"]
    Core --> Tray["Tray, Single-Instance & Window Lifecycle"]
```

### Target Directory Structure
```text
find-your-port/
├── index.html                          # Main window entrypoint
├── compact.html                        # Compact Mode window entrypoint
├── package.json                        # Svelte 5, Vite, Tailwind v4, @tauri-apps/api, plugin-global-shortcut
├── vite.config.ts                      # Multi-page Rollup input (index.html + compact.html)
├── svelte.config.js
├── src/
│   ├── main.ts                         # Main window mount
│   ├── compact.ts                      # Compact window mount
│   ├── app.css                         # Tailwind v4 dark theme tokens
│   ├── lib/
│   │   ├── types.ts                    # TS mirrors of SocketEntry, AppConfig, AppError
│   │   ├── ipc.ts                      # Typed invoke() & listen() wrappers
│   │   └── stores.svelte.ts            # Svelte 5 runes state (ports, filter, security, pins)
│   └── components/
│       ├── MainView.svelte             # Search, tabs (LISTEN/ESTABLISHED), grouping, table
│       ├── PortRow.svelte              # Icon, context, port badge, security badge, pin/kill
│       ├── SecurityDrawer.svelte       # Heuristic reasons + Trust/Allowlist button
│       ├── KillConfirmModal.svelte     # Confirmation + elevated retry prompt
│       └── CompactView.svelte          # Floating pinned-ports widget
└── src-tauri/
    ├── Cargo.toml
    ├── tauri.conf.json
    ├── capabilities/default.json
    └── src/
        ├── main.rs                     # Calls app_lib::run()
        ├── lib.rs                      # Tauri builder, plugins, ExitRequested prevent_exit, state
        ├── error.rs                    # AppError (thiserror + Serialize)
        ├── config.rs                   # AppConfig persisted in app_data_dir()/config.json
        ├── commands.rs                 # #[tauri::command] handlers
        ├── tray.rs                     # Tray icon, menu, main/compact window lifecycle
        ├── network/
        │   ├── mod.rs
        │   ├── models.rs               # SocketEntry, Protocol, SocketState, SecurityLevel
        │   ├── scanner.rs              # 1500ms Tokio loop + Notify immediate wakeup + diffing
        │   ├── proc_net_parser.rs      # Pure Rust /proc/net/{tcp,tcp6,udp,udp6} parser (cross-platform tests)
        │   ├── linux_net.rs            # /proc/<pid>/fd inode mapping + EACCES vs inode==0
        │   └── windows_net.rs          # GetExtendedTcpTable/UdpTable with buffer retry loop
        ├── process/
        │   ├── mod.rs
        │   ├── context.rs              # (pid, start_time) cache, minimal sysinfo refresh, runtime formatters
        │   └── icons.rs                # Bounded 256-entry LRU cache + Windows STA HICON / Linux XDG
        ├── security/
        │   ├── mod.rs
        │   └── heuristics.rs           # Offline rules + WinVerifyTrust (WTD_REVOCATION_CHECK_NONE)
        └── killer.rs                   # TOCTOU-verified kill, pidfd_send_signal / ShellExecuteExW / pkexec
```

---

## Proposed Changes

### 1. Project Scaffolding, Dependencies & Tauri v2 Configuration
- **Frontend (`package.json`, `vite.config.ts`):**
  - `svelte` (v5), `@sveltejs/vite-plugin-svelte`, `vite`, `typescript`, `svelte-check`, `tailwindcss` (v4 via `@tailwindcss/vite`), `@tauri-apps/api`, `@tauri-apps/plugin-global-shortcut`, `lucide-svelte`.
  - `vite.config.ts` configures `build.rollupOptions.input` with `main: "index.html"` and `compact: "compact.html"`.
- **Rust (`src-tauri/Cargo.toml`):**
  - `tauri = { version = "2", features = ["tray-icon", "image-png"] }`
  - `tauri-plugin-global-shortcut = "2"`
  - `tauri-plugin-single-instance = "2"`
  - `serde = { version = "1", features = ["derive"] }`, `serde_json = "1"`, `thiserror = "2"`, `lru = "0.12"`, `png = "0.17"`
  - `tokio = { version = "1", features = ["time", "sync", "rt"] }`
  - `sysinfo = "0.33"`
  - Windows (`[target.'cfg(windows)'.dependencies]`):
    - `windows = { version = "0.58", features = ["Win32_Foundation", "Win32_NetworkManagement_IpHelper", "Win32_Networking_WinSock", "Win32_System_Threading", "Win32_Security", "Win32_Security_Cryptography", "Win32_UI_Shell", "Win32_UI_WindowsAndMessaging", "Win32_Graphics_Gdi", "Win32_System_Com"] }`
  - Linux (`[target.'cfg(target_os = "linux")'.dependencies]`):
    - `libc = "0.2"`, `freedesktop-icons = "0.4"`
- **Tauri Config (`src-tauri/tauri.conf.json` & `capabilities/default.json`):**
  - `app.windows`: define `main` (`width: 960, height: 640, minWidth: 680, minHeight: 460`). Omit `compact` from static config and construct it dynamically via `WebviewWindowBuilder::new(app, "compact", WebviewUrl::App("compact.html".into()))` with `always_on_top(true)`, `decorations(false)`, `skip_taskbar(true)`, `inner_size(300.0, 220.0)`.
  - `capabilities/default.json`: grant `"windows": ["main", "compact"]`, permissions `["core:default", "core:window:allow-close", "core:window:allow-destroy", "core:window:allow-show", "core:window:allow-set-focus", "core:window:allow-start-dragging", "global-shortcut:default"]`.

---

### 2. Data Model, Config & IPC Contracts
- **`SocketEntry` (`src-tauri/src/network/models.rs`):**
  ```rust
  #[derive(Debug, Clone, Serialize, PartialEq, Eq)]
  #[serde(rename_all = "camelCase")]
  pub struct SocketEntry {
      pub id: String,                     // "{proto}:{local_addr}:{local_port}:{pid:?}"
      pub protocol: Protocol,             // Tcp | Udp
      pub local_addr: String,
      pub local_port: u16,
      pub remote_addr: Option<String>,
      pub remote_port: Option<u16>,
      pub state: SocketState,             // Listen | Established | Bound | Other(String)
      pub pid: Option<u32>,               // None for kernel (inode==0) or Linux EACCES
      pub process_start_time: Option<u64>,// Windows ftCreationTime / Linux /proc/<pid>/stat field 22
      pub process_name: String,           // e.g. "node.exe" or "System / Protected"
      pub display_context: String,        // e.g. "node — vite (mi-proyecto)"
      pub exe_path: Option<String>,
      pub user: Option<String>,
      pub is_elevated: bool,              // Windows TokenElevation/ACCESS_DENIED; Linux uid==0
      pub is_protected_unknown: bool,     // True when Linux /proc/<pid>/fd returned EACCES
      pub icon_key: Option<String>,       // Hash/key of exe_path for get_process_icon
      pub security_level: SecurityLevel,  // Safe | Warning | Danger
      pub security_reasons: Vec<String>,
  }
  ```
- **`AppConfig` (`src-tauri/src/config.rs`, saved at `app_data_dir()/config.json`):**
  - `pinned_targets: Vec<PinnedTarget>` (keyed by `{ protocol, local_port, process_name }`)
  - `allowlisted_exes: Vec<String>`
  - `global_shortcut: String` (default `"CommandOrControl+Shift+P"`)
  - `security_mode_enabled: bool` (default `true`)
- **IPC Commands (`src-tauri/src/commands.rs`) & Events:**
  - `get_ports() -> Result<Vec<SocketEntry>, AppError>` (triggers immediate scan if stale)
  - `kill_process(pid: u32, expected_start_time: Option<u64>, force: bool, elevated: bool) -> Result<(), AppError>`
  - `get_process_icon(icon_key: String) -> Result<Option<String>, AppError>` (returns `data:image/png;base64,...` or `data:image/svg+xml;base64,...` cached in bounded 256-entry LRU)
  - `get_config() -> Result<AppConfig, AppError>`
  - `toggle_pin(target: PinnedTarget) -> Result<AppConfig, AppError>` (broadcasts `config-updated` to `main` & `compact`)
  - `allowlist_exe(exe_path: String, trusted: bool) -> Result<AppConfig, AppError>`
  - `open_compact_mode() -> Result<(), AppError>` / `close_compact_mode() -> Result<(), AppError>`
  - **Events:** `ports-updated` (emits `Vec<SocketEntry>` only on snapshot diff), `config-updated` (`AppConfig`).
  - **`AppError` (`error.rs`):** Enum with `AccessDenied`, `ProcessExited`, `PidReused`, `ElevationCancelled`, `PolkitMissing`, `ProtectedSystemPid`, `Io(String)` serialized as `{ code, message }`.

---

### 3. Platform Network Scanners & Scanner Loop
- **Windows (`windows_net.rs`):**
  - Call `GetExtendedTcpTable` (`TCP_TABLE_OWNER_PID_ALL`, AF_INET & AF_INET6) and `GetExtendedUdpTable` (`UDP_TABLE_OWNER_PID`, AF_INET & AF_INET6) with a retry loop (up to 3 attempts) on `ERROR_INSUFFICIENT_BUFFER`.
- **Linux (`proc_net_parser.rs` + `linux_net.rs`):**
  - `proc_net_parser.rs` is platform-independent (so `cargo test` runs on Windows too). Parses `/proc/net/tcp`, `/proc/net/tcp6` (4x 32-bit little-endian words -> IPv6, including `::ffff:x.x.x.x`), `/proc/net/udp`, `/proc/net/udp6`.
  - `linux_net.rs` distinguishes `inode == 0` (kernel/`TIME_WAIT` -> `pid: None, is_protected_unknown: false`) from `EACCES` reading `/proc/<pid>/fd` (`is_protected_unknown: true`).
- **Scanner Loop (`scanner.rs`):**
  - Uses `tokio::sync::Notify` for instant wakeup when `main` or `compact` opens, plus `1500ms` interval while any window is open. Pauses completely when all windows are closed/destroyed.

---

### 4. Process Context, Bounded Icon Cache & Offline Security
- **Context (`process/context.rs`):**
  - Cache `(pid, start_time) -> ProcessMetadata` across ticks; only query `sysinfo` (`ProcessRefreshKind::nothing().with_cmd(...).with_cwd(...).with_exe(...)`) for newly observed `(pid, start_time)` pairs.
  - Format dev runtimes (`node`, `bun`, `deno`, `python`, `java`, `dotnet`, `docker-proxy`) using script/subcommand + `cwd` folder name.
- **Icons (`process/icons.rs`):**
  - 256-entry LRU cache keyed by `icon_key` (SHA/hash of `exe_path`).
  - **Windows:** Dedicated STA worker thread (`CoInitializeEx(COINIT_APARTMENTTHREADED)`) using `SHGetFileInfoW` + `DrawIconEx` into a 32-bit top-down `CreateDIBSection`, encoding to PNG via `png` crate. All `HICON`, `HDC`, `HBITMAP` wrapped in RAII `Drop` guards.
  - **Linux:** Parse `.desktop` files in XDG directories (`Icon=`) + `freedesktop-icons` lookup; return PNG or SVG data URL.
- **Security Heuristics (`security/heuristics.rs`):**
  - **Path Anomaly:** Binary in `/tmp`, `/var/tmp`, `/dev/shm`, `%TEMP%`, `%APPDATA%`, or `Downloads`.
  - **Network Exposure:** Listening on `0.0.0.0` or `::` (LAN-exposed).
  - **Deleted Binary (Linux):** `/proc/<pid>/exe` ends with ` (deleted)`.
  - **Authenticode (Windows):** `WinVerifyTrust` called on `tokio::task::spawn_blocking` with `WTD_REVOCATION_CHECK_NONE | WTD_CACHE_ONLY_URL_RETRIEVAL` (100% offline), cached by `(exe_path, file_size, mtime)`.

---

### 5. TOCTOU-Safe Process Termination & Window Lifecycle
- **Kill Flow (`killer.rs`):**
  - Guardrail: reject `PID 0` / `PID 4` (Windows) and `PID 1` (Linux) with `AppError::ProtectedSystemPid`.
  - Verify live `(pid, process_start_time)` matches `SocketEntry.process_start_time` before killing; return `AppError::PidReused` if mismatched.
  - **Unprivileged:** `pidfd_open` + `pidfd_send_signal` on Linux (fallback `kill`), `OpenProcess` + `TerminateProcess` on Windows.
  - **Elevated Retry:** On `AccessDenied`/`EPERM`, UI prompts user; Windows uses `ShellExecuteExW` (`SEE_MASK_NOCLOSEPROCESS`, `"runas"`, `SW_HIDE`, `WaitForSingleObject`, `GetExitCodeProcess` to catch `ERROR_CANCELLED`); Linux uses `pkexec kill` and surfaces clear error if Polkit agent is missing (exit 127).
- **Tray & Exit Prevention (`lib.rs` & `tray.rs`):**
  - Intercept `RunEvent::ExitRequested { api, .. }` and call `api.prevent_exit()` unless `app_state.is_quitting` is set by the Tray "Quit" menu item.
  - Closing `main` destroys its WebView; clicking Tray or triggering shortcut/`single-instance` recreates `main` and notifies `scanner.rs`.

---

## Verification Plan

### Automated Tests
1. **Rust Unit & Integration Tests (`cargo test --manifest-path src-tauri/Cargo.toml`):**
   - `proc_net_parser.rs` tests with `/proc/net/tcp`, `/proc/net/tcp6` (little-endian 32-bit word decoding + `::ffff:127.0.0.1`), `/proc/net/udp` fixtures.
   - `context.rs` runtime formatter tests (`node`, `python`, `docker-proxy`).
   - `heuristics.rs` tests (temp path, `0.0.0.0` bind, `(deleted)` exe, allowlist suppression).
   - `killer.rs` critical PID guardrail tests.
2. **Rust & Tauri Compile Check (`cargo check --manifest-path src-tauri/Cargo.toml`):**
   - Verify clean compilation on host OS.
3. **Frontend Type & Build Check (`npm run check && npm run build`):**
   - Verify `svelte-check` passes with 0 errors and Vite builds both `index.html` and `compact.html`.

### Manual Verification
1. **Live Port Detection & Context:** Start `python -m http.server 8080` or `npx vite`, verify it appears within 1.5s with icon + context, and disappears when killed.
2. **Tabs & Grouping:** Switch between `Listening` and `Active (ESTABLISHED)` tabs and toggle `Group by App`.
3. **Security Mode:** Run a test listener from `%TEMP%` or `/tmp` on `0.0.0.0`, verify Warning/Danger badge & reasons, and test Allowlist persistence across restart.
4. **Tray Memory & Lifecycle:** Close `main` to tray, verify WebView process exits while Rust tray stays alive; reopen via tray click and shortcut.
5. **On-Demand Elevation & Compact Mode:** Attempt to kill an elevated process (verify UAC / `pkexec` prompt); pin a port and verify floating Compact Mode (`always-on-top`) + quick-kill.
