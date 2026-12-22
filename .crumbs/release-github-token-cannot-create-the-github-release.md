---
id: cr-k18
title: 'Release: GITHUB_TOKEN cannot create the GitHub release'
status: open
type: bug
priority: 2
tags:
- ci
- release
created: 2026-12-21
updated: 2026-12-21
phase: ''
---

# Release: GITHUB_TOKEN cannot create the GitHub release

v0.26.2 release run: tauri-action's 'create release' failed with 'Resource not accessible by integration' on two attempts, although the job token showed Contents: write and the action SHA matched the working v0.26.1 run. Worked around by creating the release with gh (user token) and re-running; the jobs then uploaded assets fine. Suspect: workflow files changed since v0.26.1 (#112, #115). Fix options: create the release in an early job (softprops/action-gh-release) before the GUI jobs, or investigate the token restriction. 2026-12-22.
