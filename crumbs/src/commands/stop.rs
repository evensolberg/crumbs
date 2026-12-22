use std::path::Path;

use anyhow::Result;
use jiff::civil::DateTime;

use crate::store;

#[must_use]
pub fn format_elapsed(secs: i64) -> String {
    if secs < 60 {
        format!("{secs}s")
    } else if secs < 3600 {
        format!("{}m {}s", secs / 60, secs % 60)
    } else {
        format!("{}h {}m {}s", secs / 3600, (secs % 3600) / 60, secs % 60)
    }
}

/// # Errors
///
/// Returns an error if the item is not found, no active timer exists, or the store cannot be
/// updated.
pub fn run(dir: &Path, id: &str, comment: Option<&str>) -> Result<()> {
    run_impl(dir, id, comment, true)
}

/// Like [`run`] but skips the final `reindex` call.
///
/// Use this inside bulk operations that will call `reindex` once themselves
/// after the loop, to avoid one redundant reindex per item.
///
/// # Errors
///
/// Returns an error if the item is not found, no active timer exists, or the store cannot be
/// updated.
pub(crate) fn run_no_reindex(dir: &Path, id: &str, comment: Option<&str>) -> Result<()> {
    run_impl(dir, id, comment, false)
}

fn run_impl(dir: &Path, id: &str, comment: Option<&str>, do_reindex: bool) -> Result<()> {
    let (path, mut item) = store::find_by_id(dir, id)?
        .ok_or_else(|| anyhow::anyhow!("no item found with id: {id}"))?;

    let raw = std::fs::read_to_string(&path)?;
    let body = raw
        .strip_prefix("---\n")
        .and_then(|s| s.split_once("\n---\n").map(|(_, b)| b))
        .unwrap_or("");
    let existing_desc = {
        let trimmed = body.trim_start_matches('\n');
        trimmed
            .split_once('\n')
            .map_or("", |(_, rest)| rest.trim_matches('\n'))
            .to_string()
    };

    let start_ts = super::start::active_start_ts(&existing_desc)
        .ok_or_else(|| anyhow::anyhow!("No active timer for {id}"))?;

    let start_dt = DateTime::strptime(super::start::TIMESTAMP_FORMAT, &start_ts)
        .map_err(|e| anyhow::anyhow!("could not parse start timestamp '{start_ts}': {e}"))?;

    let now = crate::clock::now();
    let elapsed_secs = now.datetime().duration_since(start_dt).as_secs().max(0);
    let elapsed = format_elapsed(elapsed_secs);
    let timestamp = now.strftime(super::start::TIMESTAMP_FORMAT);

    let entry = match comment {
        Some(c) if !c.trim().is_empty() => {
            let c = crate::emoji::expand_shortcodes(c.trim());
            format!("[stop]  {timestamp}  {elapsed}  {c}")
        }
        _ => format!("[stop]  {timestamp}  {elapsed}"),
    };
    let desc = if existing_desc.is_empty() {
        entry
    } else {
        format!("{existing_desc}\n\n{entry}")
    };

    item.updated = now.date();

    let new_body = format!("\n# {}\n\n{}\n", item.title, desc);
    let frontmatter = store::to_frontmatter(&item)?;
    let new_content = format!("---\n{frontmatter}---\n{new_body}");
    store::atomic_write(&path, &new_content)?;
    if do_reindex {
        store::reindex(dir)?;
    }

    println!(
        "Stopped timer for {} — {} (elapsed: {elapsed})",
        item.id, item.title
    );
    Ok(())
}
