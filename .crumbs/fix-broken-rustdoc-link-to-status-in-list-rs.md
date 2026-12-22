---
id: cr-6os
title: Fix broken rustdoc link to Status in list.rs
status: closed
type: bug
priority: 4
tags:
- docs
created: 2026-12-21
updated: 2026-12-21
closed_reason: Link qualified as crate::item::Status; cargo doc -D warnings passes
phase: ''
---

# Fix broken rustdoc link to Status in list.rs

cargo doc -p crumbs --document-private-items with -D warnings fails: crumbs/src/commands/list.rs:119 links [`Status`], which is not in scope there. Use crate::item::Status in the link. Found 2026-12-21.

[start] 2026-12-21 17:35:21  Plan: qualify the link as crate::item::Status

[stop]  2026-12-21 17:35:48  27s
