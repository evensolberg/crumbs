use std::io::Write as _;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow};
use slugify::slugify;

use crate::item::Item;
use crate::store_config::CONFIG_FILE;

const INDEX_FILE: &str = "index.csv";

/// Whether `dir` is itself a crumbs store.
///
/// A store has `index.csv` or `crumbs.toml` directly inside it.
/// `crumbs.toml` counts so that a freshly initialised store with no items
/// yet is still recognised. `config.toml` is not a marker: it is common in
/// non-crumbs projects.
#[must_use]
pub fn is_store_dir(dir: &Path) -> bool {
    dir.join(INDEX_FILE).is_file() || dir.join(CONFIG_FILE).is_file()
}

/// Atomically overwrite `path` with `content`.
///
/// Writes to a sibling temp file then renames, so a mid-write crash or kill
/// leaves the original file intact.
///
/// # Errors
///
/// Returns an error if the temp file cannot be created, written, or renamed.
pub fn atomic_write(path: &Path, content: &str) -> Result<()> {
    let dir = path.parent().context("item path has no parent directory")?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir).context("create temp file")?;
    tmp.write_all(content.as_bytes())
        .context("write temp file")?;
    tmp.flush().context("flush temp file")?;
    tmp.persist(path)
        .map_err(|e| e.error)
        .context("rename temp file")?;
    Ok(())
}

/// Serialize `item` as the YAML frontmatter of an item file, without the
/// `---` delimiters.
///
/// `description` is left out: it lives in the Markdown body.
///
/// # Errors
///
/// Returns an error if the item cannot be serialized.
pub fn to_frontmatter(item: &Item) -> Result<String> {
    let mut fm = item.clone();
    fm.description.clear();
    // yaml_12 stops dates being quoted as YAML 1.1 timestamps;
    // no_lang_directive drops the `%YAML 1.2` line that yaml_12 adds; and
    // without prefer_block_scalars long strings stay on one line instead of
    // folding. Together they keep the format serde_yaml_ng wrote, so existing
    // files do not churn, apart from '' becoming "" (no option for that).
    let options = serde_saphyr::ser_options! {
        yaml_12: true,
        no_lang_directive: true,
        prefer_block_scalars: false,
    };
    serde_saphyr::to_string_with_options(&fm, options).context("serialize frontmatter")
}

/// Options for reading crumbs YAML (item frontmatter and batch-create input).
///
/// `null_as_string` reads a key with no value (`phase:`, `tags:`) as empty,
/// as serde_yaml_ng did. Without it serde-saphyr rejects the whole file, and
/// a hand- or `sd`-edited item would silently drop out of every listing.
#[must_use]
pub fn yaml_read_options() -> serde_saphyr::Options {
    serde_saphyr::options! { null_as_string: true }
}

/// Rewrite the YAML frontmatter of an existing item file, preserving the body verbatim.
///
/// # Errors
///
/// Returns an error if the item cannot be serialized or the file cannot be written.
pub fn rewrite_frontmatter(path: &Path, item: &Item) -> Result<()> {
    let frontmatter = to_frontmatter(item)?;
    let raw = std::fs::read_to_string(path)?;
    let body = raw
        .strip_prefix("---\n")
        .and_then(|s| s.split_once("\n---\n").map(|(_, b)| b))
        .unwrap_or("");
    atomic_write(path, &format!("---\n{frontmatter}---\n{body}"))
}

#[must_use]
pub fn item_path(dir: &Path, item: &Item) -> PathBuf {
    let slug = slugify!(&item.title, max_length = 60);
    dir.join(format!("{slug}.md"))
}

/// Build the fallback path (slug + full ID) used when the base slug collides.
///
/// Using the full ID (prefix + suffix) rather than just the suffix ensures
/// uniqueness even when items from different prefixes share the same 3-char
/// suffix and the same title slug.
fn fallback_path(dir: &Path, item: &Item) -> PathBuf {
    let slug = slugify!(&item.title, max_length = 60);
    dir.join(format!("{slug}-{}.md", item.id))
}

/// # Errors
///
/// Returns an error if the item cannot be serialized or the file cannot be created.
pub fn write_item(dir: &Path, item: &Item) -> Result<PathBuf> {
    let frontmatter = to_frontmatter(item)?;
    let body = if item.description.is_empty() {
        format!("# {}\n", item.title)
    } else {
        format!("# {}\n\n{}\n", item.title, item.description.trim())
    };
    let content = format!("---\n{frontmatter}---\n\n{body}");

    // Use create_new(true) for an atomic exclusive create, avoiding a TOCTOU
    // race between an existence check and the write.  On collision fall back to
    // the ID-suffixed path.
    let base = item_path(dir, item);
    let path = match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&base)
    {
        Ok(mut f) => {
            f.write_all(content.as_bytes()).context("write item file")?;
            base
        }
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            let fallback = fallback_path(dir, item);
            std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&fallback)
                .context("write item file (fallback path)")?
                .write_all(content.as_bytes())
                .context("write item file (fallback path)")?;
            fallback
        }
        Err(e) => return Err(e).context("write item file"),
    };
    Ok(path)
}

/// # Errors
///
/// Returns an error if the file cannot be read or parsed.
pub fn read_item(path: &Path) -> Result<Item> {
    let raw = std::fs::read_to_string(path).context("read item file")?;
    parse_item(&raw).context("parse item")
}

/// # Errors
///
/// Returns an error if the raw string lacks frontmatter delimiters or contains invalid YAML.
pub fn parse_item(raw: &str) -> Result<Item> {
    let (fm, body) = raw
        .strip_prefix("---\n")
        .and_then(|s| s.split_once("\n---\n"))
        .ok_or_else(|| anyhow!("missing frontmatter delimiters"))?;
    let mut item: Item = serde_saphyr::from_str_with_options(fm, yaml_read_options())
        .context("deserialize frontmatter")?;
    // The body must start with `# <title>` (possibly preceded by a blank line).
    // We verify the heading matches and extract everything after it as the
    // description, so hand-edits that remove the heading are detected early.
    let body_trimmed = body.trim_start_matches('\n');
    let (heading_line, rest) = body_trimmed.split_once('\n').unwrap_or((body_trimmed, ""));
    let expected_heading = format!("# {}", item.title);
    if heading_line != expected_heading {
        eprintln!(
            "warning: body heading {:?} does not match title {:?}; description may be incomplete",
            heading_line, item.title
        );
    }
    let description = rest.trim_matches('\n').to_string();
    if !description.is_empty() {
        item.description = description;
    }
    Ok(item)
}

/// Promote a legacy `depends` list to bidirectional `blocked_by`/`blocks`
/// links and rewrite both sides to disk.
///
/// Called by [`load_all`] for any item that still carries a non-empty
/// `dependencies` vec. After this function returns the item's
/// `dependencies` is empty and `blocked_by` is extended; each referenced
/// item's `blocks` list is extended and its file is rewritten atomically.
///
/// Unknown dependency IDs are still recorded in `blocked_by`; if the
/// referenced item cannot be found, only the reverse `blocks` update is
/// skipped so that cross-store or deleted references do not block migration.
///
/// Blank dependency strings and self-referencing entries (where the dep ID
/// equals the item's own ID, case-insensitively) are silently skipped and
/// do not appear in `blocked_by`.
///
/// # Errors
///
/// Returns an error if reading or rewriting any item file fails.
fn migrate_depends(path: &Path, item: &mut Item, all: &[(PathBuf, Item)]) -> Result<()> {
    let ids = std::mem::take(&mut item.dependencies);
    for dep_id in &ids {
        let dep_id = dep_id.trim();
        if dep_id.is_empty() || item.id.eq_ignore_ascii_case(dep_id) {
            continue;
        }
        let matched = all.iter().find(|(_, i)| i.id.eq_ignore_ascii_case(dep_id));

        // Use the canonical ID when the item is found; fall back to raw dep_id.
        let blocked_by_id = matched
            .map(|(_, dep_item)| dep_item.id.clone())
            .unwrap_or_else(|| dep_id.to_string());

        if !item.blocked_by.contains(&blocked_by_id) {
            item.blocked_by.push(blocked_by_id);
        }
        if let Some((dep_path, _)) = matched {
            // Read fresh from disk — a previous migration call in this same
            // load_all pass may have already updated this file.
            let mut dep = read_item(dep_path)?;
            if !dep.blocks.contains(&item.id) {
                dep.blocks.push(item.id.clone());
                rewrite_frontmatter(dep_path, &dep)?;
            }
        }
    }
    rewrite_frontmatter(path, item)?;
    Ok(())
}

/// Read every `.md` file in `dir`, returning parsed items and a count of
/// files that failed to parse.
fn read_md_items(dir: &Path) -> Result<(Vec<(PathBuf, Item)>, usize)> {
    let mut items = Vec::new();
    let mut skipped = 0usize;
    for entry in std::fs::read_dir(dir).context("read dir")? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("md") {
            match read_item(&path) {
                Ok(item) => items.push((path, item)),
                Err(e) => {
                    eprintln!("warning: skipping {}: {e}", path.display());
                    skipped += 1;
                }
            }
        }
    }
    Ok((items, skipped))
}

/// # Errors
///
/// Returns an error if the directory cannot be read.
pub fn load_all(dir: &Path) -> Result<Vec<(PathBuf, Item)>> {
    let (mut items, skipped) = read_md_items(dir)?;
    if skipped > 0 {
        eprintln!("warning: {skipped} item(s) skipped due to parse errors");
    }
    // Lazy one-time migration: promote legacy `dependencies` to blocked_by/blocks.
    let to_migrate: Vec<usize> = items
        .iter()
        .enumerate()
        .filter(|(_, (_, item))| !item.dependencies.is_empty())
        .map(|(i, _)| i)
        .collect();
    if !to_migrate.is_empty() {
        let snapshot: Vec<(PathBuf, Item)> = items.clone();
        for idx in to_migrate {
            let (path, item) = &mut items[idx];
            if let Err(e) = migrate_depends(path, item, &snapshot) {
                eprintln!(
                    "warning: depends migration failed for {}: {e}",
                    path.display()
                );
            }
        }
        // Reload all items from disk so that both sides of the migration are
        // reflected in the returned vec (blocker.blocks updated on disk above).
        (items, _) = read_md_items(dir)?;
    }
    items.sort_by(|a, b| a.1.id.cmp(&b.1.id));
    Ok(items)
}

/// # Errors
///
/// Returns an error if items cannot be loaded or the CSV index cannot be written.
pub fn reindex(dir: &Path) -> Result<()> {
    let items = load_all(dir)?;
    let index_path = dir.join(INDEX_FILE);
    let mut wtr =
        csv::Writer::from_path(&index_path).with_context(|| format!("open {INDEX_FILE}"))?;
    wtr.write_record([
        "id",
        "title",
        "status",
        "phase",
        "type",
        "priority",
        "tags",
        "created",
        "updated",
        "closed_reason",
        "blocks",
        "blocked_by",
        "due",
        "story_points",
        "resolution",
    ])?;
    for (_, item) in &items {
        wtr.write_record([
            &item.id,
            &item.title,
            &item.status.to_string(),
            &item.phase,
            &item.item_type.to_string(),
            &item.priority.to_string(),
            &item.tags.join("|"),
            &item.created.to_string(),
            &item.updated.to_string(),
            &item.closed_reason,
            &item.blocks.join("|"),
            &item.blocked_by.join("|"),
            &item.due.map(|d| d.to_string()).unwrap_or_default(),
            &item
                .story_points
                .map(|sp| sp.to_string())
                .unwrap_or_default(),
            &item.resolution,
        ])?;
    }
    wtr.flush()?;
    Ok(())
}

/// # Errors
///
/// Returns an error if the store cannot be read.
pub fn find_by_id(dir: &Path, id: &str) -> Result<Option<(PathBuf, Item)>> {
    let items = load_all(dir)?;
    let id_lower = id.to_lowercase();
    if let Some(found) = items
        .iter()
        .find(|(_, item)| item.id.to_lowercase() == id_lower)
    {
        return Ok(Some(found.clone()));
    }
    // If the input looks like a bare suffix (no '-'), try prepending the store prefix.
    if !id.contains('-') {
        let prefix = crate::store_config::load(dir).prefix;
        let full_id = format!("{prefix}-{id_lower}");
        return Ok(items
            .into_iter()
            .find(|(_, item)| item.id.to_lowercase() == full_id));
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;
    use tempfile::tempdir;

    use super::*;
    use crate::item::{Item, ItemType, Status};

    #[test]
    fn is_store_dir_detects_index_csv() {
        let dir = tempdir().unwrap();
        std::fs::write(dir.path().join("index.csv"), "").unwrap();
        assert!(is_store_dir(dir.path()));
    }

    #[test]
    fn is_store_dir_detects_crumbs_toml() {
        let dir = tempdir().unwrap();
        std::fs::write(dir.path().join("crumbs.toml"), "prefix = \"cr\"\n").unwrap();
        assert!(is_store_dir(dir.path()));
    }

    #[test]
    fn is_store_dir_rejects_empty_dir() {
        let dir = tempdir().unwrap();
        assert!(!is_store_dir(dir.path()));
    }

    #[test]
    fn is_store_dir_ignores_config_toml() {
        // `config.toml` is common in non-crumbs projects, so it is no marker.
        let dir = tempdir().unwrap();
        std::fs::write(dir.path().join("config.toml"), "prefix = \"cr\"\n").unwrap();
        assert!(!is_store_dir(dir.path()));
    }

    fn sample_item(id: &str, title: &str) -> Item {
        Item {
            id: id.to_string(),
            title: title.to_string(),
            status: Status::Open,
            item_type: ItemType::Task,
            priority: 2,
            tags: vec!["project/test".to_string()],
            created: date(2026, 3, 1),
            updated: date(2026, 3, 1),
            closed_reason: String::new(),
            dependencies: Vec::new(),
            blocks: Vec::new(),
            blocked_by: Vec::new(),
            due: None,
            description: String::new(),
            story_points: None,
            phase: String::new(),
            resolution: String::new(),
        }
    }

    // --- to_frontmatter ---
    //
    // These pin the on-disk format. A crumb file that changes shape on every
    // write churns git history, so dates stay plain, long strings stay on one
    // line, and no YAML directive appears before the frontmatter.

    #[test]
    fn to_frontmatter_writes_plain_dates() {
        let mut item = sample_item("cr-abc", "Dates");
        item.due = Some(date(2026, 4, 2));
        let fm = to_frontmatter(&item).unwrap();
        assert!(fm.contains("\ncreated: 2026-03-01\n"), "{fm}");
        assert!(fm.contains("\ndue: 2026-04-02\n"), "{fm}");
    }

    #[test]
    fn json_writes_dates_as_iso_strings() {
        // The GUI and `export --format json` read dates in this form.
        let mut item = sample_item("cr-abc", "Json");
        item.due = Some(date(2026, 4, 2));
        let v = serde_json::to_value(&item).unwrap();
        assert_eq!(v["created"], "2026-03-01");
        assert_eq!(v["due"], "2026-04-02");
        let back: Item = serde_json::from_value(v).unwrap();
        assert_eq!(back.due, item.due);
    }

    #[test]
    fn to_frontmatter_keeps_long_strings_on_one_line() {
        let mut item = sample_item("cr-abc", "Long");
        item.closed_reason = "word ".repeat(40).trim_end().to_string();
        let fm = to_frontmatter(&item).unwrap();
        assert!(
            fm.contains(&format!("\nclosed_reason: {}\n", item.closed_reason)),
            "{fm}"
        );
    }

    #[test]
    fn to_frontmatter_starts_with_the_first_field() {
        let fm = to_frontmatter(&sample_item("cr-abc", "Start")).unwrap();
        assert!(fm.starts_with("id: cr-abc\n"), "{fm}");
        assert!(fm.ends_with('\n'), "{fm}");
    }

    #[test]
    fn to_frontmatter_omits_description() {
        let mut item = sample_item("cr-abc", "Body");
        item.description = "lives in the body".to_string();
        let fm = to_frontmatter(&item).unwrap();
        assert!(!fm.contains("description"), "{fm}");
    }

    #[test]
    fn to_frontmatter_round_trips_through_parse_item() {
        let mut item = sample_item("cr-abc", "Title: with a colon");
        item.phase = String::new();
        item.closed_reason = "it's done: 'quoted' and \"double\"".to_string();
        item.blocks = vec!["cr-def".to_string()];
        let content = format!(
            "---\n{}---\n\n# {}\n",
            to_frontmatter(&item).unwrap(),
            item.title
        );
        let parsed = parse_item(&content).unwrap();
        assert_eq!(parsed.title, item.title);
        assert_eq!(parsed.closed_reason, item.closed_reason);
        assert_eq!(parsed.blocks, item.blocks);
        assert_eq!(parsed.phase, "");
    }

    // Hand or bulk edits (`sd "phase: .*" "phase:"`) can leave a key with no
    // value. serde_yaml_ng read those as empty, so the item must still parse.
    #[test]
    fn parse_item_reads_keys_without_values_as_empty() {
        let raw = "---\nid: cr-abc\ntitle: x\nstatus: open\ntype: task\npriority: 2\n\
                   tags:\nblocks:\ncreated: 2026-03-01\nupdated: 2026-03-01\n\
                   closed_reason:\nphase:\ndue:\n---\n\n# x\n";
        let item = parse_item(raw).unwrap();
        assert!(item.tags.is_empty());
        assert!(item.blocks.is_empty());
        assert_eq!(item.closed_reason, "");
        assert_eq!(item.phase, "");
        assert_eq!(item.due, None);
    }

    // --- parse_item ---

    #[test]
    fn parse_item_valid() {
        let raw = "---\nid: bc-abc\ntitle: Hello\nstatus: open\ntype: task\npriority: 2\ntags:\n  - foo\ncreated: 2026-03-01\nupdated: 2026-03-01\nclosed_reason: ''\ndependencies: []\n---\n\n# Hello\n";
        let item = parse_item(raw).unwrap();
        assert_eq!(item.id, "bc-abc");
        assert_eq!(item.title, "Hello");
        assert_eq!(item.status, Status::Open);
    }

    #[test]
    fn parse_item_missing_delimiters() {
        let raw = "id: bc-abc\ntitle: Hello\n";
        assert!(parse_item(raw).is_err());
    }

    #[test]
    fn parse_item_bad_yaml() {
        let raw = "---\n: : :\n---\n";
        assert!(parse_item(raw).is_err());
    }

    // --- write_item / read_item round-trip ---

    #[test]
    fn write_then_read_round_trip() {
        let dir = tempdir().unwrap();
        let item = sample_item("bc-xyz", "Round Trip Test");
        let path = write_item(dir.path(), &item).unwrap();
        let loaded = read_item(&path).unwrap();
        assert_eq!(loaded.id, item.id);
        assert_eq!(loaded.title, item.title);
        assert_eq!(loaded.status, item.status);
        assert_eq!(loaded.item_type, item.item_type);
        assert_eq!(loaded.priority, item.priority);
        assert_eq!(loaded.tags, item.tags);
    }

    #[test]
    fn write_item_creates_file_with_heading() {
        let dir = tempdir().unwrap();
        let item = sample_item("bc-h1t", "My Heading");
        let path = write_item(dir.path(), &item).unwrap();
        let content = std::fs::read_to_string(&path).unwrap();
        assert!(content.contains("# My Heading"));
    }

    #[test]
    fn write_item_collision_uses_fallback_path() {
        let dir = tempdir().unwrap();
        let item = sample_item("bc-col", "Collision Title");
        // Write once to occupy the base slug path.
        let p1 = write_item(dir.path(), &item).unwrap();
        // A second item with the same title gets a different file.
        let item2 = sample_item("bc-c2x", "Collision Title");
        let p2 = write_item(dir.path(), &item2).unwrap();
        assert_ne!(p1, p2);
        assert!(p2.to_string_lossy().contains("c2x"));
    }

    // --- load_all ---

    #[test]
    fn load_all_returns_all_items() {
        let dir = tempdir().unwrap();
        write_item(dir.path(), &sample_item("bc-aa1", "Alpha")).unwrap();
        write_item(dir.path(), &sample_item("bc-bb2", "Beta")).unwrap();
        let items = load_all(dir.path()).unwrap();
        assert_eq!(items.len(), 2);
    }

    #[test]
    fn load_all_skips_non_md_files() {
        let dir = tempdir().unwrap();
        std::fs::write(dir.path().join("notes.txt"), "not an item").unwrap();
        write_item(dir.path(), &sample_item("bc-cc3", "Gamma")).unwrap();
        let items = load_all(dir.path()).unwrap();
        assert_eq!(items.len(), 1);
    }

    #[test]
    fn load_all_sorted_by_id() {
        let dir = tempdir().unwrap();
        write_item(dir.path(), &sample_item("bc-zzz", "Last")).unwrap();
        write_item(dir.path(), &sample_item("bc-aaa", "First")).unwrap();
        let items = load_all(dir.path()).unwrap();
        assert_eq!(items[0].1.id, "bc-aaa");
        assert_eq!(items[1].1.id, "bc-zzz");
    }

    // --- reindex ---

    #[test]
    fn reindex_creates_csv() {
        let dir = tempdir().unwrap();
        write_item(dir.path(), &sample_item("bc-r01", "Reindex Me")).unwrap();
        reindex(dir.path()).unwrap();
        let csv_path = dir.path().join("index.csv");
        assert!(csv_path.exists());
        let content = std::fs::read_to_string(&csv_path).unwrap();
        assert!(content.contains("bc-r01"));
        assert!(content.contains("Reindex Me"));
    }

    #[test]
    fn reindex_csv_has_header() {
        let dir = tempdir().unwrap();
        reindex(dir.path()).unwrap();
        let content = std::fs::read_to_string(dir.path().join("index.csv")).unwrap();
        assert!(content.starts_with("id,title,status"));
    }

    #[test]
    fn reindex_csv_has_blocks_and_blocked_by_headers() {
        let dir = tempdir().unwrap();
        reindex(dir.path()).unwrap();
        let mut rdr = csv::Reader::from_path(dir.path().join("index.csv")).unwrap();
        let headers = rdr.headers().unwrap().clone();
        let cols: Vec<&str> = headers.iter().collect();
        assert!(
            !cols.contains(&"dependencies"),
            "dependencies column should be removed, got: {cols:?}"
        );
        assert!(
            cols.contains(&"blocks"),
            "expected blocks column, got: {cols:?}"
        );
        assert!(
            cols.contains(&"blocked_by"),
            "expected blocked_by column, got: {cols:?}"
        );
    }

    #[test]
    fn reindex_csv_writes_blocks_and_blocked_by_values() {
        let dir = tempdir().unwrap();
        let item = Item {
            blocks: vec!["cr-aaa".to_string(), "cr-bbb".to_string()],
            blocked_by: vec!["cr-zzz".to_string()],
            ..sample_item("cr-x01", "Blocker Item")
        };
        write_item(dir.path(), &item).unwrap();
        reindex(dir.path()).unwrap();

        let index_path = dir.path().join("index.csv");
        let mut rdr = csv::Reader::from_path(&index_path).unwrap();
        let headers = rdr.headers().unwrap().clone();
        let col = |name: &str| headers.iter().position(|h| h == name).unwrap();
        let blocks_idx = col("blocks");
        let blocked_by_idx = col("blocked_by");

        let row = rdr
            .records()
            .map(|r| r.unwrap())
            .find(|r| r.get(col("id")) == Some("cr-x01"))
            .expect("row for cr-x01 not found");

        assert_eq!(
            row.get(blocks_idx),
            Some("cr-aaa|cr-bbb"),
            "wrong blocks value"
        );
        assert_eq!(
            row.get(blocked_by_idx),
            Some("cr-zzz"),
            "wrong blocked_by value"
        );
    }

    #[test]
    fn reindex_and_export_csv_headers_match() {
        // Ensures the two CSV writers never drift out of sync.
        let dir = tempdir().unwrap();
        reindex(dir.path()).unwrap();
        let mut rdr = csv::Reader::from_path(dir.path().join("index.csv")).unwrap();
        let reindex_headers: Vec<String> =
            rdr.headers().unwrap().iter().map(str::to_owned).collect();

        let export_csv = crate::commands::export::items_to_string(&[], "csv").unwrap();
        let mut export_rdr = csv::Reader::from_reader(export_csv.as_bytes());
        let export_headers: Vec<String> = export_rdr
            .headers()
            .unwrap()
            .iter()
            .map(str::to_owned)
            .collect();

        assert_eq!(
            reindex_headers, export_headers,
            "reindex and export CSV headers diverged"
        );
    }

    // --- find_by_id ---

    #[test]
    fn find_by_id_found() {
        let dir = tempdir().unwrap();
        write_item(dir.path(), &sample_item("bc-f01", "Find Me")).unwrap();
        let result = find_by_id(dir.path(), "bc-f01").unwrap();
        assert!(result.is_some());
        assert_eq!(result.unwrap().1.title, "Find Me");
    }

    #[test]
    fn find_by_id_not_found() {
        let dir = tempdir().unwrap();
        let result = find_by_id(dir.path(), "bc-nope").unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn find_by_id_case_insensitive() {
        let dir = tempdir().unwrap();
        write_item(dir.path(), &sample_item("bc-f01", "Case Test")).unwrap();
        let result = find_by_id(dir.path(), "BC-F01").unwrap();
        assert!(result.is_some());
        assert_eq!(result.unwrap().1.title, "Case Test");
    }

    #[test]
    fn find_by_id_bare_suffix_expands_with_prefix() {
        let dir = tempdir().unwrap();
        // Write a crumbs.toml so the prefix is "bc" (matches item IDs used here).
        crate::store_config::save(
            dir.path(),
            &crate::store_config::StoreConfig {
                prefix: "bc".to_string(),
            },
        )
        .unwrap();
        write_item(dir.path(), &sample_item("bc-s01", "Bare Suffix")).unwrap();
        // "s01" (no dash) should expand to "bc-s01".
        let result = find_by_id(dir.path(), "s01").unwrap();
        assert!(
            result.is_some(),
            "bare suffix lookup should find bc-s01 when prefix is 'bc'"
        );
        assert_eq!(result.unwrap().1.title, "Bare Suffix");
    }

    #[test]
    fn find_by_id_bare_suffix_case_insensitive() {
        let dir = tempdir().unwrap();
        crate::store_config::save(
            dir.path(),
            &crate::store_config::StoreConfig {
                prefix: "bc".to_string(),
            },
        )
        .unwrap();
        write_item(dir.path(), &sample_item("bc-s02", "Case Bare")).unwrap();
        // Upper-cased bare suffix should still match.
        let result = find_by_id(dir.path(), "S02").unwrap();
        assert!(
            result.is_some(),
            "bare suffix lookup should be case-insensitive"
        );
        assert_eq!(result.unwrap().1.title, "Case Bare");
    }

    #[test]
    fn find_by_id_bare_suffix_wrong_prefix_returns_none() {
        let dir = tempdir().unwrap();
        // Store has prefix "bc" but item id uses "xx".
        crate::store_config::save(
            dir.path(),
            &crate::store_config::StoreConfig {
                prefix: "bc".to_string(),
            },
        )
        .unwrap();
        write_item(dir.path(), &sample_item("xx-s03", "Wrong Prefix")).unwrap();
        // "s03" with prefix "bc" gives "bc-s03" which doesn't match "xx-s03".
        let result = find_by_id(dir.path(), "s03").unwrap();
        assert!(
            result.is_none(),
            "bare suffix with mismatched prefix should return None"
        );
    }
}
