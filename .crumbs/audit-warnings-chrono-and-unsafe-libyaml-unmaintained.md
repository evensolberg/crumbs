---
id: cr-ltf
title: 'Audit warnings: chrono and unsafe-libyaml unmaintained'
status: open
type: task
priority: 3
tags:
- deps
created: 2026-12-21
updated: 2026-12-21
phase: ''
---

# Audit warnings: chrono and unsafe-libyaml unmaintained

cargo audit (2026-12-21) warns: chrono unmaintained (RUSTSEC-2026-0543), unsafe-libyaml unmaintained (RUSTSEC-2024-0449, via serde_yaml_ng), proc-macro-error unmaintained and glib VariantStrIter unsound (RUSTSEC-2024-0429) — the last two come through Tauri's Linux stack. Decide whether to replace chrono (jiff?) and whether serde_yaml_ng has a maintained-backend alternative.
