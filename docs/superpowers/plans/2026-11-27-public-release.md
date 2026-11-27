# First public GitHub release

Separate from `2026-11-26-google-sources.md`. That plan's boxes are all unticked even though
AGENTS.md says the work is built and live-tested; this release work does not resume or edit it.

Out of scope: in-app backup and restore; on-demand loading of Excalidraw.

- [x] 1. Read AGENTS.md, check the Google sources plan, write this checklist.
- [x] 2. Node 22: run the frontend suite on Node 22.22.2+, document the minimum in README.md,
      enforce it in `scripts/setup.sh`.
- [x] 3. Recording recovery: keep recovery data in `commands/recording.rs` until the WAV is
      linked in SQLite; regression test for an attachment failure then one clean retry.
- [x] 4. GitHub Actions (macOS): frontend checks on Node 22 and 24, Rust checks, clean Tauri
      bundle build. List packaged-app smoke tests that still need a person.
      Clean-copy unsigned bundle built locally (Node 24.15.0, 3 min release build, 27 MB app) and
      passed the workflow's bundle check. CI itself has not run on GitHub yet.
- [x] 5. First-commit review: font licenses and notices; local data, secrets, signing material,
      and generated binaries excluded.
      The release closeout replaced Liberation Sans 1.05 with an OFL-licensed 2.1.5 derivative.
- [x] 6. All eight AGENTS.md checks; update the handoff in AGENTS.md. Stop before `git init`.
      All eight passed on Node 24.15.0 (64 frontend, 145 Rust tests, 6 ignored). Stopped here.
