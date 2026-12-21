---
id: cr-6os
title: Fix broken rustdoc link to Status in list.rs
status: open
type: bug
priority: 4
tags:
- docs
created: 2026-12-21
updated: 2026-12-21
phase: ''
---

# Fix broken rustdoc link to Status in list.rs

cargo doc -p crumbs --document-private-items with -D warnings fails: crumbs/src/commands/list.rs:119 links [`Status`], which is not in scope there. Use crate::item::Status in the link. Found 2026-12-21.
