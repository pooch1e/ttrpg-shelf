//! Recap commands — a session's transcript, the draft written from it, and
//! saving that as notes.

use std::fs;
use std::path::PathBuf;

use serde::Serialize;
use shelf_assistant::{Job, Keys, Problem, RunningRequests};
use shelf_core::assistant::{Ending, RECAP_LIMIT, recap_prompt, split_recap};
use shelf_core::{RecapDraft, TranscriptSummary};
use tauri::State;
use tauri::ipc::Channel;

use super::providers::ReplyRequest;
use super::{AppState, CommandError, CommandResult, catalogue, now};

/// What a pasted transcript is called, as it has no file.
const PASTED_NAME: &str = "Pasted text";

/// Far more than anyone says in a day, so a bigger file was picked by mistake.
const LARGEST_TRANSCRIPT: u64 = 20 * 1024 * 1024;

/// Everything the Recap tab shows for a session.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionRecap {
    transcript: Option<TranscriptSummary>,
    draft: Option<RecapDraft>,
    /// Whether saving would replace a recap that's already a note.
    has_recap: bool,
}

#[tauri::command]
pub fn get_recap(state: State<AppState>, session_id: i64) -> CommandResult<SessionRecap> {
    let catalogue = catalogue(&state)?;
    Ok(SessionRecap {
        transcript: catalogue.transcript(session_id)?,
        draft: catalogue.recap_draft(session_id)?,
        has_recap: catalogue.has_recap(session_id)?,
    })
}

/// Reads the file here, so that a long one never passes through the web view.
#[tauri::command(async)]
pub fn import_transcript(
    state: State<AppState>,
    session_id: i64,
    path: PathBuf,
) -> CommandResult<()> {
    if fs::metadata(&path)?.len() > LARGEST_TRANSCRIPT {
        return Err(CommandError(
            "that file is too big to be a transcript".into(),
        ));
    }
    let contents = fs::read(&path)?;
    let file_name = path.file_name().unwrap_or_default().to_string_lossy();
    Ok(catalogue(&state)?.save_transcript(session_id, &file_name, &contents, now())?)
}

#[tauri::command(async)]
pub fn paste_transcript(
    state: State<AppState>,
    session_id: i64,
    text: String,
) -> CommandResult<()> {
    Ok(catalogue(&state)?.save_transcript(session_id, PASTED_NAME, text.as_bytes(), now())?)
}

#[tauri::command]
pub fn delete_transcript(state: State<AppState>, session_id: i64) -> CommandResult<()> {
    Ok(catalogue(&state)?.delete_transcript(session_id)?)
}

/// Writes a draft from the transcript, in place of any other. Gives back false,
/// and changes nothing, if it's stopped before any text arrives.
#[tauri::command]
pub async fn write_recap(
    state: State<'_, AppState>,
    keys: State<'_, Keys>,
    requests: State<'_, RunningRequests>,
    campaign_id: i64,
    session_id: i64,
    request: ReplyRequest,
    on_text: Channel<String>,
) -> Result<bool, Problem> {
    let prompt = {
        let catalogue = catalogue(&state)?;
        let records = catalogue.campaign_records(campaign_id)?;
        let transcript = catalogue.transcript_text(session_id)?;
        recap_prompt(&records, session_id, &transcript, RECAP_LIMIT)?
    };
    let Some(reply) = request
        .write(&keys, &requests, Job::Recap, &prompt, &on_text)
        .await?
    else {
        return Ok(false);
    };
    if reply.ending == Ending::Declined {
        return Err(Problem::Declined);
    }
    let parts = split_recap(&reply.text);
    let draft = RecapDraft {
        players: parts.players,
        gm: parts.gm,
        ending: reply.ending,
    };
    catalogue(&state)?.save_recap_draft(session_id, &draft)?;
    Ok(true)
}

/// Called on every keystroke, so it runs off the main thread, as `update_note` does.
#[tauri::command(async)]
pub fn save_recap_draft(
    state: State<AppState>,
    session_id: i64,
    draft: RecapDraft,
) -> CommandResult<()> {
    Ok(catalogue(&state)?.save_recap_draft(session_id, &draft)?)
}

#[tauri::command]
pub fn delete_recap_draft(state: State<AppState>, session_id: i64) -> CommandResult<()> {
    Ok(catalogue(&state)?.delete_recap_draft(session_id)?)
}

#[tauri::command]
pub fn save_recap(state: State<AppState>, session_id: i64) -> CommandResult<()> {
    Ok(catalogue(&state)?.save_recap(session_id, now())?)
}
