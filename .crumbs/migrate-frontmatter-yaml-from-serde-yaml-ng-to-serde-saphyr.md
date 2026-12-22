---
id: cr-ydp
title: Migrate frontmatter YAML from serde_yaml_ng to serde-saphyr
status: closed
type: task
priority: 2
tags:
- deps
created: 2026-12-22
updated: 2026-12-22
closed_reason: Migrated to serde-saphyr 3.1; unsafe-libyaml gone; format pinned by tests
phase: ""
---

# Migrate frontmatter YAML from serde_yaml_ng to serde-saphyr

unsafe-libyaml (via serde_yaml_ng) is unmaintained (RUSTSEC-2024-0449); the advisory recommends serde-saphyr. Frontmatter output must stay byte-identical so existing stores don't churn.

[start] 2026-12-22 08:08:36  Plan: add store::to_frontmatter (serde-saphyr with yaml_12, no_lang_directive, prefer_block_scalars=false so dates stay unquoted and long strings unfolded); route all 5 write paths through it; parse with serde_saphyr::from_str / from_slice; drop serde_yaml_ng. Tests pin the on-disk format. Accepted churn: '' becomes "" on next write.

[stop]  2026-12-22 08:23:44  15m 8s
