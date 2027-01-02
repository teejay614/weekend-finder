//! Duplicate matching (plan 1, Task 4; PRD-001 FR-4).
//!
//! Two staging rows are the same event when they have nearly the same title,
//! the same venue name and starts no more than 30 minutes apart. The source
//! doesn't matter. Task 5 uses this to keep one event that lists every source.

use chrono::Duration;

use crate::types::StagingEvent;

/// Jaro-Winkler score at or above which two cleaned titles count as the same.
const TITLE_MATCH: f64 = 0.92;

/// The widest gap between two starts that still counts as one event.
const MAX_START_GAP_MINUTES: i64 = 30;

/// Whether two staging rows describe the same event. A row missing its title,
/// start or venue name never matches, and neither does a title that is empty
/// once punctuation is dropped. The answer doesn't depend on argument order.
pub fn same_event(a: &StagingEvent, b: &StagingEvent) -> bool {
    let (Some(a_start), Some(b_start)) = (a.starts_at, b.starts_at) else {
        return false;
    };
    if (a_start - b_start).abs() > Duration::minutes(MAX_START_GAP_MINUTES) {
        return false;
    }

    let (Some(a_venue), Some(b_venue)) = (cleaned(&a.venue_name), cleaned(&b.venue_name)) else {
        return false;
    };
    if a_venue != b_venue {
        return false;
    }

    let (Some(a_title), Some(b_title)) = (cleaned(&a.title), cleaned(&b.title)) else {
        return false;
    };
    // Jaro-Winkler weighs a shared prefix, so score both ways round and keep
    // the lower one; that way the argument order can never change the answer.
    let score =
        strsim::jaro_winkler(&a_title, &b_title).min(strsim::jaro_winkler(&b_title, &a_title));
    score >= TITLE_MATCH
}

/// Lowercase, drop punctuation and squeeze spaces. `None` when nothing is
/// left, so a missing or punctuation-only name can't match.
fn cleaned(text: &Option<String>) -> Option<String> {
    clean_name(text.as_deref()?)
}

/// The cleanup used for matching titles and venue names: lowercase, no
/// punctuation, single spaces. `None` when nothing is left. Task 5 uses it to
/// keep one venue for names that clean up the same.
pub fn clean_name(text: &str) -> Option<String> {
    let kept: String = text
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect();
    let squeezed = kept.split_whitespace().collect::<Vec<_>>().join(" ");
    (!squeezed.is_empty()).then_some(squeezed)
}
