---
id: cr-lpn
title: Cargo.lock pins yanked crates
status: closed
type: task
priority: 2
tags:
- deps
created: 2026-12-21
updated: 2026-12-21
closed_reason: Updated to serde 1.0.230 and pin-project-lite 0.2.19
phase: ''
---

# Cargo.lock pins yanked crates

cargo install warns that serde, serde_core, serde_derive 1.0.229 and pin-project-lite 0.2.17 in Cargo.lock are yanked on crates.io. Run cargo update for them and check why they were yanked. Seen 2026-12-21.

[start] 2026-12-21 17:25:36  Plan: cargo update the yanked crates, check yank reasons, run tests

[stop]  2026-12-21 17:28:26  2m 50s  Updated; tests and clippy clean
