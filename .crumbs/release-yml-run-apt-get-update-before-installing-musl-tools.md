---
id: cr-4bi
title: 'release.yml: run apt-get update before installing musl-tools'
status: closed
type: task
priority: 3
tags:
- ci
created: 2026-12-21
updated: 2026-12-21
closed_reason: apt-get update before musl-tools in release.yml
phase: ''
---

# release.yml: run apt-get update before installing musl-tools

release.yml cli job runs 'sudo apt-get install -y musl-tools' with no apt-get update first. Works today, but a stale package index on the runner image can 404. Prefix with 'sudo apt-get update &&'. From the cr-o2e/cr-uuz review, 2026-12-21.

[start] 2026-12-21 17:29:10  Plan: one CI PR — apt-get update before musl-tools; workspace-wide clippy and nextest after the Linux deps step; run CI on push to main so rust-cache saves a warm cache

[stop]  2026-12-21 17:33:57  4m 47s
