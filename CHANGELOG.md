# Changelog

All notable changes to this project will be documented in this file.

## [0.26.4] - 2026-12-22

### Chore

- Handle dates and times with jiff instead of chrono

  chrono is unmaintained (RUSTSEC-2026-0543). Dates are read and
  written exactly as before, including the lenient input chrono
  allowed (`--due 2026-4-2`), and the `[start]`/`[stop]` time log is
  unchanged. Dates with negative years are no longer accepted.

## [0.26.3] - 2026-12-22

### Chore

- Read and write frontmatter with serde-saphyr instead of serde_yaml_ng

  serde_yaml_ng is built on unsafe-libyaml, which is unmaintained
  (RUSTSEC-2024-0449). Existing crumbs read exactly as before, and the
  written format is unchanged except for quote style: an empty or
  quoted value such as `phase: ''` is written as `phase: ""` the next
  time an item is saved. Both forms are valid YAML and read the same.

## [0.26.2] - 2026-12-21

### Security

- Update dependencies with known vulnerabilities: serde_json 1.0.157
  (RUSTSEC-2026-0649, -0650, -0659), url 2.5.9 (RUSTSEC-2026-0592)
  and cookie 0.18.4 (RUSTSEC-2026-0594)
- Move off yanked serde 1.0.229 and pin-project-lite 0.2.17

## [0.26.1] - 2026-12-20

### Fix

- GUI: keep new stores in the sidebar past 20

  The sidebar kept at most 20 stores, sorted by path, so once 20 were
  saved a newly added store that sorted last was dropped immediately
  and never appeared. The list is now uncapped; remove stores you no
  longer want with the sidebar's remove button.

## [0.26.0] - 2026-11-14

### Chore

- Remove the legacy config.toml migration

  Note: this is a minor bump because it removes behaviour. Stores from
  before 0.14 kept their prefix in `.crumbs/config.toml`, which crumbs
  renamed to `crumbs.toml` on first use. That file is now ignored: an
  unmigrated store gets the default `cr` prefix. To migrate one by hand,
  rename `.crumbs/config.toml` to `.crumbs/crumbs.toml`.

### Docs

- Document store_config::load fallback

### Refactor

- Trim config.toml notes and test left by the removal

### Test

- Cover a malformed crumbs.toml falling back to the default prefix

## [0.25.5] - 2026-11-14

### Chore

- Close cr-idg and clarify web/ contents in CLAUDE.md

### Docs

- Describe the pre-commit hook and close cr-46u (#95)

### Fix

- Sync GUI dist/ from sources on every Tauri build
- Make sync-dist entry check symlink-safe and visible
- Stop treating config.toml as a GUI store marker
- Only migrate config.toml when it is a crumbs config
- Warn when config.toml is not a crumbs config

  Note: a folder holding only a legacy `config.toml` (no `index.csv`, no
  `.crumbs/`) is no longer recognised as a store by the GUI. Project
  stores under `.crumbs/` still migrate as before. An unmigrated, empty
  global store opened via Open Dir now gets the init prompt; opening it as
  "global" or from recents still works.

### Refactor

- Serve the frontend from one web/ folder

## [0.25.4] - 2026-11-14

### Fix

- GUI uses local date, not UTC, for today (#93)

## [0.25.3] - 2026-11-14

### Chore

- Update dependencies (#59)
- Bump @codemirror/search in /crumbs-gui (#60)
- Bump @codemirror/language in /crumbs-gui (#61)
- Bump @codemirror/state in /crumbs-gui (#62)
- Bump tauri-plugin-dialog from 2.7.0 to 2.7.1 (#63)
- Bump @codemirror/commands in /crumbs-gui (#64)
- Bump @codemirror/view in /crumbs-gui (#65)
- Add Mergify auto-merge, CI workflow, and Dependabot grouping (#70)
- Bump @codemirror/autocomplete (#71)
- Bump the cargo-all group across 1 directory with 13 updates (#87)
- Bump the codemirror group across 1 directory with 5 updates (#82)
- Bump @humanfs/node from 0.16.7 to 0.16.8 in /crumbs-gui (#81)
- Bump the npm-other group across 1 directory with 3 updates (#79)
- Refresh Cargo and npm lockfiles (#91)

### Docs

- Add close-via-CLI and gitignore index rules (#88)

### Fix

- Accept --type and --status values in any case (v0.25.3) (#92)

## [0.25.2] - 2026-07-08

### Chore

- Bump rand in the cargo group across 1 directory (#42)
- Remove spurious crumbs/Cargo.lock (#44)
- Batch dependency updates (Cargo + npm)
- Batch dependency updates (Cargo + npm)

### Fix

- GUI store resolution fails to append .crumbs to project root paths (v0.25.2) (#57)

## [0.25.1] - 2026-04-11

### Chore

- Update crumb state (cr-nk8 in-progress, add cr-kwh)
- Close cr-nk8 (GUI multi-select complete)
- Bump version to v0.24.0
- Close cr-kwh (depends field removed)
- Bump version to 0.25.0 (#38)
- Update CHANGELOG for v0.25.1

### Docs

- Add multi-select bulk-edit design spec (cr-nk8)
- Add implementation plan for GUI multi-select bulk edit (cr-nk8)
- Add implementation plan for removing depends field (cr-kwh)

### Feat

- GUI multi-select and bulk edit (cr-nk8)

### Fix

- Migrate_depends edge cases — blank IDs, self-cycles, test init (#39)
- Move Created/Updated to bottom of properties panel (#40)

### Refactor

- Remove depends field, auto-migrate to blocked_by/blocks (cr-kwh) (#37)

## [0.23.1] - 2026-04-11

### Chore

- Bump version to v0.23.1

### Fix

- Resolve drag-drop target before clearing highlights (#35)

## [0.23.0] - 2026-04-11

### Chore

- Update dependencies
- Ignore .worktrees/ directory
- Close cr-ghd (bulk ops implemented in PR #32)
- Bump version to v0.23.0

### Docs

- Update README for crumbs.toml and localStorage state
- Document bulk update and bulk close in SKILL.md and README
- Fix inaccurate --status open --phase --all example in SKILL.md

### Feat

- Batch-create, file import, rename import→pull (v0.22.0) (#30)
- Right-justify counts in crumbs stats (v0.22.1) (#31)
- Bulk update and close via filter flags (#32)

### GUI

- Emoji picker divider + dependency nav chips (#33)
- CRUD links from properties pane (#34)

## [0.21.0] - 2026-04-08

### Chore

- Bump version to 0.19.3 (#24)
- Sort type filter dropdown alphabetically (cr-gnf) (#27)
- Bump version to 0.21.0

### Feat

- Add blocks and blocked_by to reindex CSV (cr-2m8) (#22)
- Add resolution field (PR/commit reference) to items (#23)
- Markdown export with group-by field (cr-rxy) (#25)
- Rename config.toml to crumbs.toml with auto-migration (cr-vzh) (#28)
- Persist GUI filters and sort order per store (cr-k7r) (#29)

### Fix

- Add #editor-area.hidden rule to fix preview toggle (cr-onl) (#26)

### Refactor

- Extract shared row formatter from list and search (cr-e3q) (#21)

## [0.19.0] - 2026-04-06

### Chore

- Bump flatted from 3.4.1 to 3.4.2 in /crumbs-gui
- Bump version to 0.17.2
- Revert unrelated crumb file change from branch
- Close cr-vcm and push related crumb files
- Close cr-kel (phase field reordering complete)
- Update CHANGELOG and skill for v0.19.0

### Docs

- Sync README and skill with current CLI
- Tighten --sort help; annotate CreateArgs default
- Document run_structured_commands invariant (cr-mvk)

### Feat

- Add ValueEnum to SortKey for shell completions
- Add phase field for roadmap grouping (#13)
- Show phase as inline badge in list output
- Pad phase badge to widest phase for column alignment (0.18.1)
- Add badges to search output — align with list format (cr-7z0) (#19)
- Stop timer on close; prompt for reason interactively (0.18.3) (#20)

### Fix

- Swap Type and Priority order in Properties panel
- Swap Type and Priority filter order in toolbar
- Mirror Type/Priority swap in dist files; restore CHANGELOG
- Make SortKey Display infallible (Copilot review on PR #10)
- Use vec! for ValueEnum test comparison (Copilot review on PR #10)
- Move closed_reason to body when reopening a crumb
- Skip serializing empty closed_reason; add append+reopen test
- Next skips open blockers; --tag AND semantics; preview top-aligned (#12)
- Sync dist files with source; add deps/due columns to reindex CSV
- Add column-order assertion; rename test; document [ ] intent
- Allow struct_excessive_bools on UpdateArgs; fix SKILL.md note
- Use display width for phase padding; tighten test; fix README
- Precompute spaces string; add Unicode-width padding test
- Trim phase_filter in list::run, not in main.rs (cr-9ot) (#17)
- Reset all filter state on store switch (cr-74x) (#18)

### Perf

- Compute phase display widths once; avoid double measurement

### Refactor

- Bundle create::run args into CreateArgs struct (#8)
- Split expand_shortcodes and main() to fix too_many_lines (#9)
- Tighten SortKey Display and test per review
- Extract apply_status helper; add edge-case tests
- Move phase field to appear after status across all surfaces

## [0.17.1] - 2026-03-30

### Chore

- Merge chrono imports and add append subcommand test
- Bump version to 0.17.1

### Docs

- Document append subcommand in README and skill

### Feat

- Add append subcommand and bold ID in create output
- GUI polish, cursor fix, date button, resizable outline panel (#5)

### Fix

- Append subcommand alias and confirmation message
- Drop .white() from create ID style for theme consistency
- Address Copilot review comments on append PR
- Remove output_label from test that doesn't assert on it
- Move output_label out of UpdateArgs into a run() parameter
- Restore run() signature; add run_labeled() for append subcommand
- Hide run_labeled from API docs; collapse version bumps in changelog

## [0.16.5] - 2026-03-16

### Chore

- Export snippet from CM6 bundle
- Bump version to 0.16.3
- Bump version to 0.16.4
- Bump version to 0.16.5

### Docs

- Add keyboard shortcuts & help modal design spec

### Feat

- Toolbar restructure and help modal HTML
- Help modal styles
- Keyboard shortcuts and help modal

### Fix

- Code review — modal guards, openDeleteModal, kbd scope, blank line
- Cmd+F modal guard, clarify Cmd+F help text
- Address Copilot review comments on keyboard shortcuts PR
- Address second round of Copilot review comments
- Address third round of Copilot review comments
- Address fourth round of Copilot review comments
- Improve help modal layout — wider, less cramped
- Improve kbd styling consistency in help modal
- Stop Escape propagation in all per-modal/per-element handlers

## [0.16.2] - 2026-03-12

### Feat

- V0.16.2 — list --type, update --title, fix move path resolution

## [0.16.1] - 2026-03-10

### Chore

- Bump version to 0.16.1

### Feat

- Redesign body editor UX
- Replace double-Esc discard with explicit S/E/R prompt

### Fix

- Use "resume" instead of "cancel" in discard prompt
- Use Alt+b/f for word navigation (macOS terminal compatibility)

## [0.16.0] - 2026-03-10

### Chore

- Add ratatui, ratatui-textarea, and crossterm deps
- Bump version to 0.16.0; fix lint warnings in body.rs
- Add ESLint to crumbs-gui; wire into just lint; fix JS warnings

### Docs

- Document crumbs body command in README

### Feat

- Add body command helper functions with unit tests
- Implement body command TUI editor
- Wire crumbs body command into CLI

## [0.15.1] - 2026-03-10

### Chore

- Add CodeMirror 6 bundle for GUI editor upgrade
- Bump version to 0.15.0
- Move emoji button into the format toolbar
- Bump version to 0.15.1

### Docs

- Add reference to Pragmatic Rust Guidelines in CLAUDE.md
- Add design spec for GUI editor enhancements (cr-4eq, cr-8r8)
- Add implementation plan for GUI editor enhancements

### Feat

- Replace textarea with CodeMirror 6 editor in GUI
- Color-code item types in GUI table (cr-kos)
- Enable line wrapping in GUI editor
- Add format toolbar and editor keyboard shortcuts to GUI
- Add editor keyboard shortcuts (delete/move line)
- Add Mod-0 shortcut for normal (non-heading) text
- Color-code headings by level, remove underline in editor

### Fix

- Walk ancestor dirs to find local .crumbs store (cr-v7e)

### Test

- Add bare suffix lookup tests for find_by_id and show

## [0.14.5] - 2026-03-10

### Chore

- Bump version to 0.14.5

### Fix

- GUI drag-and-drop via event delegation + module dragItemId
- Replace HTML5 DnD with pointer-event drag simulation for GUI

## [0.14.4] - 2026-03-10

### Chore

- Add emoji module, new crumb items, update dist and changelog

### Fix

- Move/import resolve destination via resolve_dir (v0.14.4)

## [0.14.3] - 2026-03-09

### Feat

- Default export filename crumbs_export.<ext> for --output
- GUI Created/Updated table columns (v0.14.3)

### Fix

- Add dialog:allow-save permission; left-align status/priority cols
- Change default export filename to crumbs_export.<ext>

### Refactor

- Extract rewrite_frontmatter, collapse Create/C, split_csv

## [0.13.2] - 2026-03-08

### Chore

- Finalize CHANGELOG for v0.12.0

### Docs

- Update README, SKILL.md, CLAUDE.md for time tracking (v0.12.0)
- Show ID before -m comment in start/stop examples

### Feat

- Start/stop timer + fix description in frontmatter (v0.11.6)

### Fix

- Make start/stop comment a positional arg (no -m flag needed)
- Restore -m flag for start/stop comment so ID can go last

## [0.11.5] - 2026-03-08

### Feat

- Multi-show, list --verbose, --append, defer --until (v0.11.5)

## [0.9.1] - 2026-03-08

### Chore

- Add recent crumbs task items

### Feat

- Blocked-by selector modal in GUI (v0.9.0)

### Fix

- Description leaks into frontmatter; --dir ignores .crumbs (v0.9.1)

## [0.8.2] - 2026-03-07

### Chore

- Rename release job to 'Publish release'; attach crumbs.skill
- Update publish recipe; add dist recipe for local builds

### Docs

- Update README with GUI overview, screenshot, and table fixes
- Update SKILL.md with platform global store paths and story_points

### Feat

- Add Tauri GUI, restructure as workspace (v0.8.2)

### Fix

- Add missing title arg to update::run test calls
- Install cargo-tauri in GUI CI job before building
- Install correct Rust target per GUI matrix entry
- Add icon.ico required for Windows GUI build
- Add icon.ico to tauri.conf.json bundle icons for Windows build

## [0.6.3] - 2026-03-06

### Fix

- Hide --dir/--global from -h; visible in --help (v0.6.3)

## [0.6.2] - 2026-03-06

### Fix

- Use 'global' keyword for --to/--from; add skills/SKILL.md (v0.6.2)

## [0.6.1] - 2026-03-06

### Fix

- Make --to/--to-global and --from/--from-global mutually required
- Enforce --to/--from flags at parse time, bump to v0.6.1

## [0.6.0] - 2026-03-06

### Chore

- Close completed crumbs, update changelog, reformat main.rs

### Feat

- Add blocked/deferred statuses and block/defer/move/import (v0.6.0)

## [0.5.4] - 2026-03-06

### Fix

- Robustness and security improvements (v0.5.4)

## [0.5.3] - 2026-03-05

### Chore

- Switch release recipes to cargo install
- Simplify releasea recipe
- Remove Obsidian Base file
- Attach crumbs.skill to GitHub releases via publish recipe
- Bump version to 0.5.3

### Docs

- Add Obsidian Base for crumbs store
- Move Obsidian Base to repo root
- Add crumbs Claude skill for task management workflows

### Feat

- Case-insensitive ID lookup and glob prefix for global store

### Fix

- Use global_dir() comparison for glob prefix suggestion

## [0.5.2] - 2026-03-05

### Feat

- Allow multiple comma-separated targets in link command

## [0.5.1] - 2026-03-05

### Feat

- Add link command and --message flag to update

## [0.5.0] - 2026-03-05

### Feat

- Add export command with CSV, JSON, and TOON formats

## [0.4.1] - 2026-03-05

### Docs

- Update README for v0.4.0
- Add PowerShell completion instructions to README

### Feat

- Allow bare ID suffix without prefix in all commands

## [0.4.0] - 2026-03-05

### Chore

- Bump version to 0.4.0

### Feat

- Next command and due date support

## [0.3.0] - 2026-03-05

### CI

- Upload binaries to existing release on tag push

### Chore

- Bump version to 0.3.0

### Feat

- Edit, stats commands and --priority filter on list

## [0.2.0] - 2026-03-05

### Chore

- Bump dialoguer 0.11→0.12, toml 0.8→1.0
- Replace deprecated serde_yaml with serde_yml

### Feat

- V0.2.0 — color output for list and show

### Fix

- Rename --description to --message, short flag -m

## [0.1.9] - 2026-03-05

### Feat

- V0.1.9 — shell completions and -D for description

## [0.1.8] - 2026-03-05

### Feat

- V0.1.8 — dependency tracking via --depends

## [0.1.7] - 2026-03-05

### Feat

- V0.1.7 — delete, prefix, description, --all, --type

## [0.1.4] - 2026-03-05

### Feat

- Add --version / -V flag

## [0.1.3] - 2026-03-05

### Fix

- Respect --global flag for crumbs init

## [0.1.2] - 2026-03-05

### Chore

- Remove status.md

### Doc

- Use single quotes in examples, add shell tip

### Feat

- Friendly message when re-running init on existing store

### Fix

- Correct cargo strip flag in justfile

## [0.1.1] - 2026-03-05

### Chore

- Remove unused dependencies
- Bump version to 0.1.1

### Ci

- Add release workflow

### Doc

- Initial commit

<!-- generated by git-cliff -->
