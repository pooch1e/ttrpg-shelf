//! Sources — what went with a question and what didn't, so you can check what
//! the assistant knew. Kept with each reply, so names are as they were then.

use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Sources {
    pub has_brief: bool,
    pub characters: Vec<String>,
    pub recaps: Vec<String>,
    pub notes: Vec<String>,
    /// Notes and recaps that didn't fit.
    pub left_out: Vec<String>,
    /// How many earlier questions, with their replies, didn't fit.
    pub earlier_left_out: usize,
}
