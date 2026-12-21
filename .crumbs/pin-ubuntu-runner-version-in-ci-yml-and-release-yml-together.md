---
id: cr-uuz
title: Pin ubuntu runner version in ci.yml and release.yml together
status: closed
type: task
priority: 2
tags:
- ci
- mergify
created: 2026-07-09
updated: 2026-12-21
closed_reason: All Ubuntu runners pinned to ubuntu-26.04 in ci.yml and release.yml
phase: ''
---

# Pin ubuntu runner version in ci.yml and release.yml together

Copilot review on PR #70 flagged that ci.yml's use of ubuntu-latest could break when GitHub updates the default image, especially combined with version-specific apt packages like libwebkit2gtk-4.1-dev. Decided not to fix in PR #70 because pinning only ci.yml would create drift from release.yml (which also uses ubuntu-latest unpinned) -- the fix needs to pin both workflows to the same Ubuntu version in lockstep so CI validates against the same OS the release build uses.

[start] 2026-12-21 08:15:37  On chore/ci-linux-gui-env

[stop]  2026-12-21 08:30:21  14m 44s
