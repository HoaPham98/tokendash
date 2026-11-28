# Releasing TokenDash

This guide covers signing key management and the automated GitHub Actions release pipeline for **TokenDash** (`HoaPham98/tokendash`).

## 1. Ed25519 Signing Key Setup (One-Time)

Tauri's updater verifies downloaded artifacts against an Ed25519 public key before installing.

- **Public key (`plugins.updater.pubkey`)**: Stored in [`src-tauri/tauri.conf.json`](../src-tauri/tauri.conf.json) and shipped inside the app binary.
- **Private key (`~/.tauri/tokendash.key`)**: **Never commit this file to Git.** Keep it outside the repository (e.g. `~/.tauri/tokendash.key`) and back it up securely.

If you ever need to generate a fresh keypair:

```sh
pnpm tauri signer generate -w ~/.tauri/tokendash.key
```

Copy the generated `.pub` contents into `plugins.updater.pubkey` in `src-tauri/tauri.conf.json`.

## 2. GitHub Repository Secrets

Before triggering a release workflow, configure these secrets in **GitHub → Repository Settings → Secrets and variables → Actions**:

| Secret | Required | Value |
| --- | --- | --- |
| `TAURI_SIGNING_PRIVATE_KEY` | Yes | Full contents of `~/.tauri/tokendash.key` |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | If key is encrypted | Passphrase entered when generating the key (omit or leave empty if generated without one) |

`GITHUB_TOKEN` is provided automatically by GitHub Actions with `contents: write` permission in `.github/workflows/release.yml`.

## 3. Cutting a Release

1. **Bump versions consistently** across all three manifests:
   - `package.json` (`"version"`)
   - `src-tauri/Cargo.toml` (`version`)
   - `src-tauri/tauri.conf.json` (`"version"`)

2. **Verify locally and push to `main`**:
   ```sh
   pnpm check
   pnpm build
   cargo test --manifest-path src-tauri/Cargo.toml
   ```
   Wait for `.github/workflows/ci.yml` to pass across `windows-latest`, `macos-latest`, and `ubuntu-22.04`.

3. **Create and push a version tag** matching `v*`:
   ```sh
   git tag v0.2.0
   git push origin v0.2.0
   ```
   (Alternatively, run **Release** manually from the GitHub Actions tab via `workflow_dispatch`.)

4. **Verify published release assets**:
   The matrix builds 4 targets via `tauri-apps/tauri-action@v0` and publishes to GitHub Releases:
   - **Windows (`x86_64-pc-windows-msvc`)**: NSIS installer (`*-setup.exe` + `.sig`)
   - **macOS (`aarch64-apple-darwin` & `x86_64-apple-darwin`)**: `.dmg` and updater bundle (`.app.tar.gz` + `.sig`)
   - **Linux (`x86_64-unknown-linux-gnu`)**: `.AppImage` (+ `.sig`) and `.deb`
   - **Updater manifest**: Combined `latest.json` consumed by `https://github.com/HoaPham98/tokendash/releases/latest/download/latest.json`

## 4. Rotating Keys

If `TAURI_SIGNING_PRIVATE_KEY` is lost or rotated:

1. Generate a new keypair and update `plugins.updater.pubkey` in `src-tauri/tauri.conf.json`.
2. Update `TAURI_SIGNING_PRIVATE_KEY` in GitHub Actions Secrets.
3. Users running builds tied to the old public key cannot auto-update to releases signed by the new key; instruct them to re-run `install.ps1` / `install.sh`.
