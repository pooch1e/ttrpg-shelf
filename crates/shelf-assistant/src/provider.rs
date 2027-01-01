//! Providers — the companies the assistant can use. Both take requests in
//! Claude's format, so all that differs here is where they're sent.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    Claude,
    DeepSeek,
}

/// Points a debug build at a stand-in server, so the app can be tried without a key.
#[cfg(debug_assertions)]
const TEST_URL_VARIABLE: &str = "SHELF_PROVIDER_URL";

impl Provider {
    /// What its key is filed under in the keychain, so don't change it.
    pub fn id(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::DeepSeek => "deepseek",
        }
    }

    pub(crate) fn url(self) -> String {
        #[cfg(debug_assertions)]
        if let Ok(test_url) = std::env::var(TEST_URL_VARIABLE) {
            return test_url;
        }
        match self {
            Self::Claude => "https://api.anthropic.com",
            Self::DeepSeek => "https://api.deepseek.com/anthropic",
        }
        .to_owned()
    }
}
