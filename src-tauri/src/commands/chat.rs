//! Chat commands — asking the assistant, and the brief and conversation kept
//! for each campaign.

use shelf_assistant::{Job, Keys, Problem, RunningRequests};
use shelf_core::assistant::{CHAT_LIMIT, Exchange, chat_prompt};
use tauri::State;
use tauri::ipc::Channel;

use super::providers::ReplyRequest;
use super::{AppState, CommandResult, catalogue, now};

#[tauri::command]
pub fn get_brief(state: State<AppState>, campaign_id: i64) -> CommandResult<String> {
    Ok(catalogue(&state)?.brief(campaign_id)?)
}

/// Called on every keystroke, so it runs off the main thread, as `update_note` does.
#[tauri::command(async)]
pub fn set_brief(state: State<AppState>, campaign_id: i64, brief: String) -> CommandResult<()> {
    Ok(catalogue(&state)?.set_brief(campaign_id, &brief)?)
}

#[tauri::command]
pub fn get_chat(state: State<AppState>, campaign_id: i64) -> CommandResult<Vec<Exchange>> {
    Ok(catalogue(&state)?.chat(campaign_id)?)
}

#[tauri::command]
pub fn clear_chat(state: State<AppState>, campaign_id: i64) -> CommandResult<()> {
    Ok(catalogue(&state)?.clear_chat(campaign_id)?)
}

/// Answers a question, and saves it with its reply. Gives back nothing, and
/// saves nothing, if it's stopped before any text arrives.
#[tauri::command]
pub async fn ask_assistant(
    state: State<'_, AppState>,
    keys: State<'_, Keys>,
    requests: State<'_, RunningRequests>,
    campaign_id: i64,
    question: String,
    request: ReplyRequest,
    on_text: Channel<String>,
) -> Result<Option<Exchange>, Problem> {
    let (prompt, sources) = {
        let catalogue = catalogue(&state)?;
        let records = catalogue.campaign_records(campaign_id)?;
        let conversation = catalogue.chat(campaign_id)?;
        chat_prompt(&records, &conversation, &question, CHAT_LIMIT)?
    };
    let Some(reply) = request
        .write(&keys, &requests, Job::Chat, &prompt, &on_text)
        .await?
    else {
        return Ok(None);
    };
    let exchange = Exchange {
        id: 0,
        question,
        reply: reply.text.trim().to_owned(),
        ending: reply.ending,
        provider: request.provider().id().to_owned(),
        sources,
    };
    let saved = catalogue(&state)?.add_exchange(campaign_id, exchange, now())?;
    Ok(Some(saved))
}
