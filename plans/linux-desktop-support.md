# Linux desktop support (Tauri)
Status: in_progress
Last updated: 2025-12-29
Plan ID: LDESK

## Purpose
Enable Linux desktop support for Codex Tracker (Tauri app) with Linux builds/tests passing and documented run instructions.

## Definition of done
- Desktop app builds on Linux and launches.
- App data paths resolve correctly on Linux via Tauri base directories.
- README documents Linux desktop prerequisites and build/run steps.
- Web UI and Rust checks pass.

## Scope
In:
- Linux build prerequisites for Tauri
- Desktop build/run on Linux
- Documentation updates for Linux desktop
Out:
- Distribution packaging (AppImage/DEB/RPM) unless required for tests

## Constraints
- Keep macOS behaviour unchanged
- Prefer official Tauri guidance and minimal config changes

## Artefacts
- `apps/desktop/src-tauri/tauri.conf.json`
- `apps/desktop/src-tauri/src/app/startup.rs`
- `README.md`
- `apps/web/*`

## Checklist (states)
- [x] Linux desktop build prerequisites documented
- [ ] Tauri desktop app builds on Linux
- [ ] Desktop app launches and writes data to correct path
- [x] Tests/builds pass (Rust + web)

## Notes
- `cargo tauri build` succeeded through .deb/.rpm bundles, but AppImage bundling failed with `failed to run linuxdeploy`.

## Tasks (actions)
- [x] LDESK-01 Review Tauri Linux prerequisites and capture in README (artefact: `README.md`)
- [ ] LDESK-02 Run desktop build on Linux: `cd apps/desktop && cargo tauri build` (artefact: `apps/desktop`)
- [ ] LDESK-03 Validate app data paths on Linux (artefact: `apps/desktop/src-tauri/src/app/startup.rs`)
- [x] LDESK-04 Update README with Linux desktop run/build steps (artefact: `README.md`)
- [x] LDESK-05 Run Rust checks: `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (artefact: repo root)
- [x] LDESK-06 Build web UI: `cd apps/web && npm install && npm run build` (artefact: `apps/web`)
- [ ] LDESK-07 Smoke test: launch desktop app and verify UI loads (artefact: built binary)
