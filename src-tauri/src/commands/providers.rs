//! Provider commands — your keys for the assistant's providers, and getting a
//! reply from one. No command ever gives a key back.

use serde::Deserialize;
use shelf_assistant::{Job, Keys, Problem, Provider, ProviderClient, Reply, RunningRequests};
use shelf_core::assistant::{Ending, Prompt};
use tauri::State;
use tauri::ipc::Channel;

/// Who should write a reply, and an ID for stopping it.
#[derive(Deserialize)]
pub struct ReplyRequest {
    id: String,
    provider: Provider,
    model: String,
}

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

fn client(keys: &Keys, provider: Provider) -> Result<ProviderClient, Problem> {
    let key = keys.get(provider)?.ok_or(Problem::NoKey)?;
    ProviderClient::new(provider, &key)
}

impl ReplyRequest {
    pub(super) fn provider(&self) -> Provider {
        self.provider
    }

    /// Writes the reply, passing text on as it arrives. Gives back nothing if it's
    /// stopped before there is any.
    pub(super) async fn write(
        &self,
        keys: &Keys,
        requests: &RunningRequests,
        job: Job,
        prompt: &Prompt,
        on_text: &Channel<String>,
    ) -> Result<Option<Reply>, Problem> {
        let client = client(keys, self.provider)?;
        // The sheet may close before the end, but the reply is still worth having.
        let pass_on = |text: &str| drop(on_text.send(text.to_owned()));
        let stopped = requests.start(&self.id);
        let reply = client
            .write(&self.model, job, prompt, pass_on, stopped)
            .await;
        requests.finish(&self.id);
        let reply = reply?;
        let is_nothing = reply.ending == Ending::Stopped && reply.text.is_empty();
        Ok((!is_nothing).then_some(reply))
    }
}

#[tauri::command]
pub fn stop_assistant(requests: State<RunningRequests>, request_id: String) {
    requests.stop(&request_id);
}
