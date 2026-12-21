---
id: cr-98w
title: 'CI: warm the cargo cache from main'
status: open
type: task
priority: 3
tags:
- ci
created: 2026-12-21
updated: 2026-12-21
phase: ''
---

# CI: warm the cargo cache from main

ci.yml runs only on pull_request, so rust-cache never saves a cache on main and every new PR starts cold. Since cr-iiw the job builds the crumbs-gui tests (full Tauri/webkit codegen + link), which makes the cold build several minutes longer. Add push: branches: [main] (or a cache-warm job). From the cr-iiw simplify pass, 2026-12-21.
