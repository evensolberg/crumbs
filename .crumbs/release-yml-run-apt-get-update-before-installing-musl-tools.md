---
id: cr-4bi
title: 'release.yml: run apt-get update before installing musl-tools'
status: open
type: task
priority: 3
tags:
- ci
created: 2026-12-21
updated: 2026-12-21
phase: ''
---

# release.yml: run apt-get update before installing musl-tools

release.yml cli job runs 'sudo apt-get install -y musl-tools' with no apt-get update first. Works today, but a stale package index on the runner image can 404. Prefix with 'sudo apt-get update &&'. From the cr-o2e/cr-uuz review, 2026-12-21.
