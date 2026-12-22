use jiff::civil::Date;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Parse a `YYYY-MM-DD` date the way crumbs always has.
///
/// crumbs used chrono until 0.26.3, and users and hand-edited files rely on
/// its leniency: single-digit months and days (`2026-4-2`) and surrounding
/// whitespace are accepted. jiff's own `FromStr` differs (it rejects those
/// and accepts `20260402` and datetimes), so every date read goes through
/// here instead: CLI flags, frontmatter, JSON from the GUI, and CSV import.
///
/// # Errors
///
/// Returns an error if `s` is not a valid calendar date in that format, or
/// its year is negative.
pub fn parse_date(s: &str) -> anyhow::Result<Date> {
    let date = Date::strptime("%Y-%m-%d", s.trim())?;
    // jiff writes negative years as `-000001`, which `%Y` cannot read back,
    // so such a date would make its item unreadable on the next load.
    anyhow::ensure!(date.year() >= 0, "year must not be negative: {s:?}");
    Ok(date)
}

/// Serde adapter for `Date` fields: writes `YYYY-MM-DD`, reads with [`parse_date`].
pub mod date_serde {
    use super::{Date, Deserialize, Deserializer, Serializer, parse_date};

    /// # Errors
    ///
    /// Returns the serializer's error.
    pub fn serialize<S: Serializer>(date: &Date, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(date)
    }

    /// # Errors
    ///
    /// Returns an error if the value is not a string or not a valid date.
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Date, D::Error> {
        let s = String::deserialize(d)?;
        parse_date(&s).map_err(serde::de::Error::custom)
    }
}

/// Serde adapter for `Option<Date>` fields; see [`date_serde`].
pub mod opt_date_serde {
    use super::{Date, Deserialize, Deserializer, Serializer, parse_date};

    /// # Errors
    ///
    /// Returns the serializer's error.
    #[allow(clippy::ref_option)] // serde's `with` passes `&Option<T>`
    pub fn serialize<S: Serializer>(date: &Option<Date>, s: S) -> Result<S::Ok, S::Error> {
        match date {
            Some(d) => s.collect_str(d),
            None => s.serialize_none(),
        }
    }

    /// # Errors
    ///
    /// Returns an error if the value is present but not a valid date.
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Date>, D::Error> {
        Option::<String>::deserialize(d)?
            .map(|s| parse_date(&s).map_err(serde::de::Error::custom))
            .transpose()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Open,
    InProgress,
    Blocked,
    Deferred,
    Closed,
}

impl std::fmt::Display for Status {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Open => write!(f, "open"),
            Self::InProgress => write!(f, "in_progress"),
            Self::Blocked => write!(f, "blocked"),
            Self::Deferred => write!(f, "deferred"),
            Self::Closed => write!(f, "closed"),
        }
    }
}

impl std::str::FromStr for Status {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // Case-insensitive so CLI flags like `--status Open` are accepted.
        match s.to_ascii_lowercase().as_str() {
            "open" => Ok(Self::Open),
            "in_progress" | "in-progress" => Ok(Self::InProgress),
            "blocked" => Ok(Self::Blocked),
            "deferred" => Ok(Self::Deferred),
            "closed" => Ok(Self::Closed),
            other => Err(format!("unknown status: {other}")),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ItemType {
    #[default]
    Task,
    Bug,
    Feature,
    Epic,
    Idea,
}

impl std::fmt::Display for ItemType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Task => write!(f, "task"),
            Self::Bug => write!(f, "bug"),
            Self::Feature => write!(f, "feature"),
            Self::Epic => write!(f, "epic"),
            Self::Idea => write!(f, "idea"),
        }
    }
}

impl std::str::FromStr for ItemType {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // Case-insensitive so CLI flags like `--type Bug` are accepted.
        match s.to_ascii_lowercase().as_str() {
            "task" => Ok(Self::Task),
            "bug" => Ok(Self::Bug),
            "feature" => Ok(Self::Feature),
            "epic" => Ok(Self::Epic),
            "idea" => Ok(Self::Idea),
            other => Err(format!("unknown type: {other}")),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    pub id: String,
    pub title: String,
    pub status: Status,
    #[serde(rename = "type")]
    #[allow(clippy::struct_field_names)]
    pub item_type: ItemType,
    pub priority: u8,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(with = "date_serde")]
    pub created: Date,
    #[serde(with = "date_serde")]
    pub updated: Date,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub closed_reason: String,
    /// Kept for **deserialisation only** — migrated to `blocked_by`/`blocks`
    /// on first load; never serialised back to disk.
    #[serde(default, skip_serializing)]
    pub dependencies: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocks: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocked_by: Vec<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "opt_date_serde"
    )]
    pub due: Option<Date>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story_points: Option<u8>,
    /// Free-form phase or milestone label (e.g. "phase-1", "2026-Q2").
    ///
    /// Intentionally `String` (not `Option<String>`) with only `#[serde(default)]`
    /// so the key is **always** written to YAML frontmatter as `phase: ''` when
    /// unset. This allows external tools (`sd`, `yq`, grep) to bulk-edit phase
    /// assignments without needing to add the key first. Old items without the
    /// field deserialise cleanly as `""`.
    #[serde(default)]
    pub phase: String,
    /// PR or commit URL/reference that resolved this item (e.g. "owner/repo#42").
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub resolution: String,
}

pub const FIBONACCI: &[u8] = &[1, 2, 3, 5, 8, 13, 21];

#[must_use]
pub fn is_fibonacci(n: u8) -> bool {
    FIBONACCI.contains(&n)
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- parse_date ---
    //
    // crumbs read dates with chrono's NaiveDate rules before moving to jiff;
    // users and hand-edited files rely on that leniency.

    #[test]
    fn parse_date_accepts_what_chrono_accepted() {
        let d = jiff::civil::date(2026, 4, 2);
        for s in [
            "2026-04-02",
            "2026-4-2",
            "2026-04-2",
            " 2026-04-02",
            "2026-04-02 ",
            "+2026-04-02",
        ] {
            assert_eq!(parse_date(s).unwrap(), d, "{s:?}");
        }
    }

    #[test]
    fn parse_date_rejects_what_chrono_rejected() {
        for s in [
            "",
            "20260402",
            "2026-04-02T10:00",
            "2026-02-30",
            "02026-04-02",
            "04/02/2026",
        ] {
            assert!(parse_date(s).is_err(), "{s:?}");
        }
    }

    #[test]
    fn parse_date_rejects_negative_years() {
        // jiff writes year -1 as `-000001`, which `%Y` cannot read back, so
        // an item with such a date would vanish on its next load.
        for s in ["-1-01-01", "-0001-01-01", "-9999-12-31"] {
            assert!(parse_date(s).is_err(), "{s:?}");
        }
    }

    #[test]
    fn item_dates_deserialize_leniently() {
        let json = r#"{"id":"cr-a","title":"t","status":"open","type":"task","priority":2,
                       "created":"2026-3-1","updated":" 2026-03-01","due":"2026-4-2"}"#;
        let item: Item = serde_json::from_str(json).unwrap();
        assert_eq!(item.created, jiff::civil::date(2026, 3, 1));
        assert_eq!(item.updated, jiff::civil::date(2026, 3, 1));
        assert_eq!(item.due, Some(jiff::civil::date(2026, 4, 2)));
    }

    #[test]
    fn item_without_due_deserializes_as_none() {
        let json = r#"{"id":"cr-a","title":"t","status":"open","type":"task","priority":2,
                       "created":"2026-03-01","updated":"2026-03-01"}"#;
        let item: Item = serde_json::from_str(json).unwrap();
        assert_eq!(item.due, None);
    }

    // --- Status ---

    #[test]
    fn status_display() {
        assert_eq!(Status::Open.to_string(), "open");
        assert_eq!(Status::InProgress.to_string(), "in_progress");
        assert_eq!(Status::Blocked.to_string(), "blocked");
        assert_eq!(Status::Deferred.to_string(), "deferred");
        assert_eq!(Status::Closed.to_string(), "closed");
    }

    #[test]
    fn status_from_str_valid() {
        assert_eq!("open".parse::<Status>().unwrap(), Status::Open);
        assert_eq!("in_progress".parse::<Status>().unwrap(), Status::InProgress);
        assert_eq!("in-progress".parse::<Status>().unwrap(), Status::InProgress);
        assert_eq!("blocked".parse::<Status>().unwrap(), Status::Blocked);
        assert_eq!("deferred".parse::<Status>().unwrap(), Status::Deferred);
        assert_eq!("closed".parse::<Status>().unwrap(), Status::Closed);
    }

    #[test]
    fn status_from_str_invalid() {
        assert!("done".parse::<Status>().is_err());
        assert!("".parse::<Status>().is_err());
    }

    #[test]
    fn status_from_str_ignores_case() {
        assert_eq!("OPEN".parse::<Status>().unwrap(), Status::Open);
        assert_eq!("In_Progress".parse::<Status>().unwrap(), Status::InProgress);
        assert_eq!("In-Progress".parse::<Status>().unwrap(), Status::InProgress);
        assert_eq!("Closed".parse::<Status>().unwrap(), Status::Closed);
    }

    #[test]
    fn status_round_trip() {
        for s in [
            Status::Open,
            Status::InProgress,
            Status::Blocked,
            Status::Deferred,
            Status::Closed,
        ] {
            assert_eq!(s.to_string().parse::<Status>().unwrap(), s);
        }
    }

    // --- ItemType ---

    #[test]
    fn item_type_display() {
        assert_eq!(ItemType::Task.to_string(), "task");
        assert_eq!(ItemType::Bug.to_string(), "bug");
        assert_eq!(ItemType::Feature.to_string(), "feature");
        assert_eq!(ItemType::Epic.to_string(), "epic");
        assert_eq!(ItemType::Idea.to_string(), "idea");
    }

    #[test]
    fn item_type_from_str_valid() {
        assert_eq!("task".parse::<ItemType>().unwrap(), ItemType::Task);
        assert_eq!("bug".parse::<ItemType>().unwrap(), ItemType::Bug);
        assert_eq!("feature".parse::<ItemType>().unwrap(), ItemType::Feature);
        assert_eq!("epic".parse::<ItemType>().unwrap(), ItemType::Epic);
        assert_eq!("idea".parse::<ItemType>().unwrap(), ItemType::Idea);
    }

    #[test]
    fn item_type_from_str_invalid() {
        assert!("story".parse::<ItemType>().is_err());
        assert!("".parse::<ItemType>().is_err());
    }

    #[test]
    fn item_type_from_str_ignores_case() {
        assert_eq!("Task".parse::<ItemType>().unwrap(), ItemType::Task);
        assert_eq!("BUG".parse::<ItemType>().unwrap(), ItemType::Bug);
        assert_eq!("Feature".parse::<ItemType>().unwrap(), ItemType::Feature);
        assert_eq!("ePiC".parse::<ItemType>().unwrap(), ItemType::Epic);
        assert_eq!("IDEA".parse::<ItemType>().unwrap(), ItemType::Idea);
    }

    #[test]
    fn item_type_round_trip() {
        for t in [
            ItemType::Task,
            ItemType::Bug,
            ItemType::Feature,
            ItemType::Epic,
            ItemType::Idea,
        ] {
            assert_eq!(t.to_string().parse::<ItemType>().unwrap(), t);
        }
    }
}
