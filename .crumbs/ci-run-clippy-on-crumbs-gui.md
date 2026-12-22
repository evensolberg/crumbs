---
id: cr-6vz
title: 'CI: run clippy on crumbs-gui'
status: closed
type: task
priority: 3
tags:
- ci
- gui
created: 2026-12-21
updated: 2026-12-21
closed_reason: CI clippy now runs --workspace after the Linux deps step
phase: ''
---

# CI: run clippy on crumbs-gui

ci.yml runs clippy only for -p crumbs, so the GUI backend is never held to -D warnings. Add -p crumbs-gui after the Linux deps step (it needs them to build). Clean locally as of 2026-12-21. From the cr-iiw review.

[start] 2026-12-21 17:29:10  Plan: one CI PR — apt-get update before musl-tools; workspace-wide clippy and nextest after the Linux deps step; run CI on push to main so rust-cache saves a warm cache

[stop]  2026-12-21 17:33:57  4m 47s
