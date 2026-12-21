---
id: cr-o2e
title: Extract shared Linux GUI build deps into a composite action
status: closed
type: task
priority: 2
tags:
- ci
- mergify
created: 2026-07-09
updated: 2026-12-21
closed_reason: Linux GUI deps in .github/actions/install-gui-linux-deps, used by both workflows
phase: ''
---

# Extract shared Linux GUI build deps into a composite action

Simplify pass on PR #70 flagged that ci.yml and release.yml both independently declare the same apt-get install list (libwebkit2gtk-4.1-dev, libappindicator3-dev, librsvg2-dev, patchelf) for building crumbs-gui on Linux. This is an exact duplicate tied to the Tauri/webkit2gtk version -- if it ever needs to change, both files must be updated in lockstep or CI and release builds silently diverge. Deferred because fixing it means touching release.yml, which is outside PR #70's scope (dependency automation). Extract into a composite action, e.g. .github/actions/install-gui-linux-deps/action.yml, and have both workflows call it. Consider bundling with cr-uuz (ubuntu runner pinning) since both are about keeping ci.yml and release.yml's Linux/GUI build environment in sync.

[start] 2026-12-21 08:15:37  On chore/ci-linux-gui-env

[2026-12-21] Plan: composite action .github/actions/install-gui-linux-deps; ci.yml and release.yml call it. Bundled with cr-uuz (pin all ubuntu runners to ubuntu-26.04, what ubuntu-latest resolves to today) and cr-iiw (nextest crumbs-gui in CI).

[stop]  2026-12-21 08:30:21  14m 44s
