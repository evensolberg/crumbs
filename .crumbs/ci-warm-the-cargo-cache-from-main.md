---
id: cr-98w
title: 'CI: warm the cargo cache from main'
status: closed
type: task
priority: 3
tags:
- ci
created: 2026-12-21
updated: 2026-12-21
closed_reason: CI also runs on push to main so rust-cache saves a shared cache
phase: ''
---

# CI: warm the cargo cache from main

ci.yml runs only on pull_request, so rust-cache never saves a cache on main and every new PR starts cold. Since cr-iiw the job builds the crumbs-gui tests (full Tauri/webkit codegen + link), which makes the cold build several minutes longer. Add push: branches: [main] (or a cache-warm job). From the cr-iiw simplify pass, 2026-12-21.

[start] 2026-12-21 17:29:10  Plan: one CI PR — apt-get update before musl-tools; workspace-wide clippy and nextest after the Linux deps step; run CI on push to main so rust-cache saves a warm cache

[stop]  2026-12-21 17:33:57  4m 47s
