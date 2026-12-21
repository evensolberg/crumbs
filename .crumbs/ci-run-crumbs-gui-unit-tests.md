---
id: cr-iiw
title: 'CI: run crumbs-gui unit tests'
status: closed
type: task
priority: 2
tags:
- ci
- gui
created: 2026-11-13
updated: 2026-12-21
closed_reason: CI runs cargo nextest -p crumbs-gui (replaces cargo check)
phase: ''
---

# CI: run crumbs-gui unit tests

ci.yml only runs `cargo check -p crumbs-gui`, so the 15 unit tests in crumbs-gui/src-tauri/src/commands.rs (to_path, has_store, etc.) never run in CI. Add `cargo test -p crumbs-gui` (or nextest) after the Linux GUI deps step. Found while fixing cr-nmx, 2026-11-13.

[start] 2026-12-21 08:15:37  On chore/ci-linux-gui-env

[stop]  2026-12-21 08:30:21  14m 44s
