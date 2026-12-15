use chrono::Utc;

mod slug;
pub use slug::{is_windows_reserved_name, join_slug, slugify, MAX_SLUG_LEN};

/// ISO-8601/RFC-3339 timestamp — used instead of a raw epoch number so the
/// on-disk YAML frontmatter stays human-readable (a core "local-first, it's
/// just plain files" selling point) and so `created_at` doesn't need the
/// `number | null` TS type specta gives f64/u64.
pub fn now_iso8601() -> String {
    Utc::now().to_rfc3339()
}
