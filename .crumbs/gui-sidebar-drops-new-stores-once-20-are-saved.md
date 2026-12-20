---
id: cr-6ju
title: GUI sidebar drops new stores once 20 are saved
status: closed
type: bug
priority: 1
tags:
- gui
- sidebar
created: 2026-12-20
updated: 2026-12-20
closed_reason: 'Fixed in 0.26.1: sidebar store list uncapped'
phase: ''
---

# GUI sidebar drops new stores once 20 are saved

addRecentStore pushes, sorts alphabetically, then slice(0, 20). With 20 saved stores, a new one sorting last is cut immediately (seen with /Volumes/SSD/Source/vsm-studio).

[start] 2026-12-20 16:13:55  Plan: remove the 20-store cap

[2026-12-20] Plan: move the list logic into web/stores.js as a pure withRecentStore(stores, path) with no cap; cover it with node:test in stores.test.js; addRecentStore calls it.

[stop]  2026-12-20 16:19:34  5m 39s  Fixed on fix/gui-recent-stores-cap
