# Linux CLI support
Status: in_progress
Last updated: 2025-12-29
Plan ID: LCLI

## Purpose
Enable first-class Linux support for the CLI version of Codex Tracker, using XDG paths and cross-platform browser opening, with Linux builds/tests passing.

## Definition of done
- CLI runs on Linux and stores config/data in XDG paths by default.
- `BROWSER` env override works; `xdg-open` is used on Linux by default.
- README documents Linux install/run + paths.
- `cargo fmt`, `cargo clippy`, and `cargo test` pass; web UI builds cleanly.

## Scope
In:
- CLI path resolution (data/config) for Linux
- Cross-platform browser open behaviour
- Documentation for Linux CLI usage
- Linux build/test verification
Out:
- Desktop/Tauri packaging (handled in separate plan)
- Linux release automation (backlog)

## Constraints
- Keep macOS behaviour unchanged
- Minimal, readable changes
- Avoid new dependencies if possible

## Artefacts
- `apps/cli/src/dirs.rs`
- `apps/cli/src/config.rs`
- `apps/cli/src/main.rs`
- `README.md`
- `docs/plan-cli.md`

## Checklist (states)
- [x] Linux data/config resolution uses XDG defaults with env overrides
- [x] CLI browser open works on Linux and macOS
- [x] README documents Linux CLI usage and paths
- [x] Tests/builds pass (Rust + web)

## Tasks (actions)
- [x] LCLI-01 Add XDG data dir resolution + `CODEX_TRACKER_DATA_DIR` override (artefact: `apps/cli/src/dirs.rs`)
- [x] LCLI-02 Add XDG config dir resolution + `CODEX_TRACKER_CONFIG_DIR` override (artefact: `apps/cli/src/config.rs`)
- [x] LCLI-03 Make browser open cross-platform with `xdg-open` on Linux + `BROWSER` override (artefact: `apps/cli/src/main.rs`)
- [x] LCLI-04 Update README with Linux CLI install/run + XDG paths (artefact: `README.md`)
- [x] LCLI-05 Run Rust checks: `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (artefact: repo root)
- [x] LCLI-06 Build web UI: `cd apps/web && npm install && npm run build` (artefact: `apps/web`)
- [x] LCLI-07 Smoke run CLI on Linux and confirm URL opens (artefact: `apps/cli`)
