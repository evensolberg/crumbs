---
id: cr-6vz
title: 'CI: run clippy on crumbs-gui'
status: open
type: task
priority: 3
tags:
- ci
- gui
created: 2026-12-21
updated: 2026-12-21
phase: ''
---

# CI: run clippy on crumbs-gui

ci.yml runs clippy only for -p crumbs, so the GUI backend is never held to -D warnings. Add -p crumbs-gui after the Linux deps step (it needs them to build). Clean locally as of 2026-12-21. From the cr-iiw review.
