//! shelf-assistant — everything the assistant needs from outside the app: the
//! companies that run the language models, and the system's keychain, where
//! your keys for them are kept.

mod client;
mod keys;
mod problem;
mod provider;
mod running;

pub use client::{Job, ProviderClient, Reply};
pub use keys::{Keys, SecretStore, SystemKeychain};
pub use problem::Problem;
pub use provider::Provider;
pub use running::RunningRequests;
