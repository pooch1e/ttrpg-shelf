//! Provider commands — your keys for the assistant's providers. They're saved
//! and checked here, and no command gives one back.

use shelf_assistant::{Keys, Problem, Provider, ProviderClient};
use tauri::State;

/// Off the main thread, because macOS may stop to ask for permission.
#[tauri::command(async)]
pub fn has_provider_key(keys: State<Keys>, provider: Provider) -> Result<bool, Problem> {
    Ok(keys.get(provider)?.is_some())
}

#[tauri::command(async)]
pub fn save_provider_key(
    keys: State<Keys>,
    provider: Provider,
    key: String,
) -> Result<(), Problem> {
    keys.set(provider, &key)
}

#[tauri::command(async)]
pub fn remove_provider_key(keys: State<Keys>, provider: Provider) -> Result<(), Problem> {
    keys.remove(provider)
}

#[tauri::command]
pub async fn check_provider_key(
    keys: State<'_, Keys>,
    provider: Provider,
    model: String,
) -> Result<(), Problem> {
    client(&keys, provider)?.check(&model).await
}

pub(super) fn client(keys: &Keys, provider: Provider) -> Result<ProviderClient, Problem> {
    let key = keys.get(provider)?.ok_or(Problem::NoKey)?;
    ProviderClient::new(provider, &key)
}
