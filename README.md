<p align="center">
  <img src="static/icon.svg" width="128" alt="tokendash" />
</p>

<h1 align="center">tokendash</h1>

<p align="center">
  <img src="https://img.shields.io/badge/Tauri-2.x-24C8DB?style=flat-square&logo=tauri&logoColor=white" alt="Tauri 2" />
  <img src="https://img.shields.io/badge/SvelteKit-5-FF3E00?style=flat-square&logo=svelte&logoColor=white" alt="SvelteKit 5" />
  <img src="https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-0F172A?style=flat-square" alt="Cross-Platform" />
  <img src="https://img.shields.io/badge/Powered%20by-ccusage-22C55E?style=flat-square" alt="Powered by ccusage" />
  <img src="https://img.shields.io/badge/License-MIT-3B82F6?style=flat-square" alt="MIT License" />
</p>

<p align="center">
  <img src="docs/assets/dashboard-overview.png" alt="TokenDash Analytics Dashboard" width="900" />
</p>

<p align="center">
  Cross-platform local AI usage &amp; cost analytics dashboard and system-tray daemon, powered by <code>ccusage</code> and Tauri 2.
</p>

---

## Installation

Install the latest desktop tray daemon and web dashboard with a single command:

### Windows (PowerShell)

```powershell
irm https://raw.githubusercontent.com/HoaPham98/tokendash/main/install.ps1 | iex
```

To pin a specific release version:

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/HoaPham98/tokendash/main/install.ps1))) -Version v0.1.0
```

### macOS & Linux (`sh` / `curl`)

```sh
curl -fsSL https://raw.githubusercontent.com/HoaPham98/tokendash/main/install.sh | sh
```

To pin a specific release version:

```sh
TOKENDASH_VERSION=v0.1.0 curl -fsSL https://raw.githubusercontent.com/HoaPham98/tokendash/main/install.sh | sh
```

- **macOS**: Installs `/Applications/TokenDash.app` for Apple Silicon (`arm64`) or Intel (`x64`) and strips the quarantine attribute automatically.
- **Linux (`x86_64`)**: Downloads the AppImage to `~/.local/bin/tokendash`, marks it executable, and creates `~/.local/share/applications/tokendash.desktop`.

### Manual Downloads & OS Security Notes

Pre-built installers (`*-setup.exe` for Windows, `.dmg` / `.app.tar.gz` for macOS, `.AppImage` / `.deb` for Linux) are attached to every release on the [GitHub Releases](https://github.com/HoaPham98/tokendash/releases/latest) page.

> **First-Launch Notes (macOS Gatekeeper & Windows SmartScreen):**
> Release artifacts are signed for Ed25519 auto-updates, not notarized with Apple Developer ID or Microsoft Authenticode certificates yet.
> - **macOS**: If downloaded manually via a browser instead of `install.sh`, clear quarantine before launching: `xattr -dr com.apple.quarantine /Applications/TokenDash.app`.
> - **Windows**: If SmartScreen prompts on a manual `.exe` launch, choose **More info → Run anyway**.

## Auto-Update

TokenDash checks for signed updates (`latest.json` verified via Ed25519) in the background ~5 seconds after startup without blocking the tray or dashboard:

- **System Tray**: Displays the running version (`TokenDash (vX.Y.Z)`) and switches the menu action from `Check for App Updates` to `Update TokenDash (vA.B.C)` when a newer release is found.
- **Web Dashboard (`/system`)**: Shows an amber update indicator on **System & API** in the sidebar and provides a **TokenDash App** card with release notes and a one-click **Update & Restart** action.

## Features

- **Real-Time Web Analytics Dashboard (`http://127.0.0.1:3848`)**
  - **Overview (`/`)**: Total cost, average daily burn, total tokens, Prompt Cache efficiency & estimated savings, interactive **Cost vs. Stacked Tokens** trend chart, Top Models ranking, and a 26-week activity heatmap.
  - **Trends (`/trends`)**: Daily vs. Monthly granularity with stacked breakdowns by **Agent** or **Model** and period-over-period deltas.
  - **Models & Cost (`/models`)**: Sortable unit economics table (`$/1M Tokens`, Input/Output/Cache Read breakdown, cost share %) and Prompt Caching ROI.
  - **Sessions (`/sessions`)**: Searchable, filterable, sortable session explorer with per-session `model_breakdowns` slide-over drawer and **CSV / JSON** export.
  - **System & API (`/system`)**: TokenDash app updates, `ccusage` CLI version check & 1-click update, LAN daemon URL, and exposed HTTP endpoints reference.
- **Human-Readable Model Labels**: Automatically resolves official model names from [`models.dev`](https://models.dev) (cached 24h locally) and separates thinking-effort tiers (`High`, `Medium`, `Low`, `Tiered`, `Thinking`), with zero-latency local fallback.
- **Cross-Platform System Tray Daemon**: Headless background daemon with **Start at Login** toggle (`tauri-plugin-autostart`) across Windows, macOS, and Linux.
- **Zero Embedded Binaries**: Automatically discovers `ccusage` in your OS data directory or `PATH`, or bootstraps the platform-matching `@ccusage/ccusage-*` binary on first run.
- **Local HTTP API for External Clients**: Exposes `/api/usage`, `/api/sessions`, and `/api/analytics` on port `3848` for custom scripts, status bars, and desktop decor clients (see [`examples/`](./examples/README.md)).

## Building from Source

### Prerequisites

- **Node.js** (18+) & **pnpm**
- **Rust** toolchain (`rustup`, `cargo`) + [Tauri 2 system prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS:
  - **Windows**: WebView2 & MSVC Build Tools
  - **macOS**: Xcode Command Line Tools
  - **Linux**: `libwebkit2gtk-4.1-dev`, `libayatana-appindicator3-dev`, `libgtk-3-dev`, `libssl-dev`, `librsvg2-dev`

## Quick Start

1. Install frontend dependencies:
   ```bash
   pnpm install
   ```

2. Build the static web dashboard (embedded into the Rust daemon via `rust_embed`):
   ```bash
   pnpm build
   ```

3. Run in development or build a release binary:
   ```bash
   # Development
   pnpm tauri dev

   # Production bundle
   pnpm tauri build
   ```

4. Run checks & tests:
   ```bash
   pnpm check
   cargo test --manifest-path src-tauri/Cargo.toml
   ```

For maintainer instructions on cutting signed releases via GitHub Actions, see [`docs/RELEASING.md`](./docs/RELEASING.md).

## Examples & Integrations

Optional desktop decor integrations (Rainmeter skin, Lively Wallpaper) and custom API client snippets live in [`examples/`](./examples/README.md).

## License & Credits

- Licensed under the **MIT License**.
- Powered by [`ccusage`](https://github.com/ryoppippi/ccusage) (MIT License) and model metadata from [`models.dev`](https://models.dev). See [THIRD_PARTY_LICENSES.md](./THIRD_PARTY_LICENSES.md) for details.
