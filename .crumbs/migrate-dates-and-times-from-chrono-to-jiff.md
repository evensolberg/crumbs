---
id: cr-z6e
title: Migrate dates and times from chrono to jiff
status: closed
type: task
priority: 2
tags:
- deps
created: 2026-12-22
updated: 2026-12-22
closed_reason: Migrated to jiff 1.1; parse_date keeps chrono's lenient input; formats pinned by tests
phase: ""
---

# Migrate dates and times from chrono to jiff

chrono is unmaintained (RUSTSEC-2026-0543); the advisory recommends jiff or time. On-disk formats (frontmatter dates, index.csv, [start]/[stop] log lines) must not change.

[start] 2026-12-22 08:30:35  Plan: pin date/time formats (YAML, JSON, CSV, [start]/[stop] log lines) with tests that pass on chrono; then swap chrono for jiff 1.x (civil::Date for NaiveDate, Zoned::now() for Local::now(), strftime/strptime with the same format strings, SignedDuration for elapsed time). On-disk formats must not change.

[stop]  2026-12-22 08:38:30  7m 55s
