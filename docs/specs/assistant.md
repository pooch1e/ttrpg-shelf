# Spec: Assistant

An add-on that knows your campaign. It answers questions and writes descriptions during a game, and turns a recording of the last session into a recap for the next one.

- **Issue:** [#10](https://github.com/pooch1e/ttrpg-shelf/issues/10)
- **Status:** slices 1 to 5 built. Not yet tried with a real key, on a Mac or with a real recording. See [What's left](#whats-left)
- **Related:** [Game invitations](game-invitations.md), which can include the player recap

## The problem

Running a game means inventing a tavern, a smell or a stranger's name on the spot, while remembering what you said about them six weeks ago. Between games, somebody has to remember what happened. The notes exist, but nobody has time to search them mid-scene, and nobody wants to write up four hours of play afterwards.

## What we're building

One **Assistant** button in the top right corner, opening a sheet with two tabs:

- **Chat** describes places, sets scenes, invents NPCs and answers questions about the campaign.
- **Recap** takes a transcript of a session and drafts two things: a short player-safe "Previously on…" and fuller GM notes.

Anything worth keeping is saved as an ordinary note. Shelf doesn't record audio. A separate app does that, and Shelf imports its transcript.

## Decisions

These were agreed in a design session in January 2027.

| # | Decision | Why |
|---|---|---|
| 1 | **Another app records and transcribes.** Shelf imports the text. | Long recordings, microphone permission and speech models are most of the work, and good free apps already do it. This proves recaps are useful first. |
| 2 | **Claude and DeepSeek**, chosen in settings, each with your own API key. | You can compare writing and price. Both are open for chat and recaps. See [Privacy](#privacy) for how they differ. |
| 3 | **One add-on with two tabs**, like Characters and Initiative. | The jobs share a campaign and a provider, but a recap is a document to edit and a chat is a conversation. |
| 4 | **Replies and recaps are saved as notes** in the existing database, not as JSON files. | Notes can already be searched, edited and linked. A second copy would need keeping in step. |
| 5 | **Every note is sent with a question, except those marked private.** | A campaign's text is small and cheap to send, and the assistant can't recall what it wasn't given. |
| 6 | **One saved chat per campaign**, cleared by **New chat**. | You come back to where you were, with no list of old chats to manage. |
| 7 | **A recap has two parts**, for players and for the GM, saved as two notes. | Loose ends and missed clues would spoil things for players. |
| 8 | **The transcript is kept with its session** until you delete it. Only **Write recap** sends it. | You can redo a recap later. It's too long to send with every question. |

### Defaults, not yet discussed

Each of these is easy to change in review.

- The cheapest model of each provider is the default, and the model can be changed in settings.
- The shortcut is **⌘I**.
- The assistant only writes text. It can't change notes or characters, or look things up online.
- Replies appear as plain text, as notes do today, and are never treated as HTML.
- If a recap comes back without a clear split, all of it goes in the GM part. Nothing reaches the player part by accident.

## How it works for you

### Setting up

1. Turn on **Assistant** in Add-ons. It starts off.
2. Open its settings. Choose Claude or DeepSeek, paste a key and press **Test connection**.
3. Settings name the company that will receive your campaign text, and link to where you get a key.

### Chat

```
┌ Assistant ───────────────────┐
│ Campaign: [Dead Planet    ▾] │
│ [ Chat ]  [ Recap ]          │
│                              │
│ You                          │
│ Describe the airlock         │
│                              │
│ Assistant                    │
│ Rust flakes drift in the red │
│ light. Someone has scratched │
│ a tally into the door...     │
│ [Save as note] [Copy]        │
│ Used: brief, 4 characters,   │
│ 12 notes ▸                   │
│                              │
│ Place · Scene · NPC · Recall │
│ ┌──────────────────────────┐ │
│ │ Ask or describe…         │ │
│ └──────────────────────────┘ │
│ [New chat]            [Send] │
└──────────────────────────────┘
```

- The four buttons start a prompt for you to finish, such as "Describe this place: ". They don't send anything.
- Replies appear as they're written. **Send** becomes **Stop**, and stopping keeps what has arrived.
- **Save as note** creates a note in this campaign, titled from your question. You can link it to a session or character in Notes.
- **Used** lists exactly what was sent, and anything left out.
- **Campaign brief** is a text box for the system, setting, tone and house rules. It goes with every question.

### Recap

```
┌ Assistant ───────────────────┐
│ Campaign: [Dead Planet    ▾] │
│ [ Chat ]  [ Recap ]          │
│ Session: [3 · 12 Jan      ▾] │
│                              │
│ Transcript: session-3.md     │
│ 31,400 words  [Delete]       │
│ [Write recap]                │
│                              │
│ For players                  │
│ ┌──────────────────────────┐ │
│ │ Previously, the crew…    │ │
│ └──────────────────────────┘ │
│ For the GM                   │
│ ┌──────────────────────────┐ │
│ │ NPCs met · Loot · Loose… │ │
│ └──────────────────────────┘ │
│ [Save both as notes]         │
└──────────────────────────────┘
```

1. Record the session in the other app, and export its transcript.
2. In **Recap**, pick the session and import the file, or paste the text.
3. Press **Write recap**. The session's own notes are sent with the transcript, except private ones.
4. Edit both parts, then save. Nothing is saved as a note until you do.

If that session already has a recap, Shelf asks before replacing it. The draft survives closing the sheet and quitting.

### When something goes wrong

| What happened | What you see |
|---|---|
| No key yet | A short explanation and a button to settings |
| Key refused | "Claude didn't accept this key", with a link to settings |
| No credit left | Says so, with a link to the provider's billing page |
| Offline, or the provider is busy | Your text stays in the box, with **Try again** |
| The reply was cut off by the length limit | What arrived is kept, and marked as cut short |
| The provider declined to answer | Says it declined. Horror games may meet this |
| Transcript too long for the model | Says so before sending anything |

## Which recording app?

Both of these are free, open source and transcribe on the Mac. This comes from their documentation. Neither has been tested yet.

| | [MacParakeet](https://github.com/moona3k/macparakeet) | [HushScribe](https://github.com/drcursor/HushScribe) |
|---|---|---|
| Licence | GPL-3.0 | MIT |
| Needs | macOS 14.2+, Apple Silicon | macOS 26+, Apple Silicon |
| Microphone only | Yes | Yes, as a "Voice Memo" |
| Saves as | Text, Markdown, JSON and others | Markdown, in a folder you choose |
| Says who spoke | Yes, with some speech models | Only for other people on a call; voice memos have one speaker |

**Start with MacParakeet.** It runs on older macOS, exports more formats and labels speakers. Turn off HushScribe's silence timeout if you use it, as it stops after two quiet minutes by default. [Meetily](https://github.com/Zackriya-Solutions/meetily) isn't listed because Markdown export and speaker names are in its paid version.

Shelf accepts any `.txt` or `.md` file, so it isn't tied to either.

## Accounts and cost

Apps can't use a claude.ai login, so both providers need an API key. [Anthropic's rules](https://code.claude.com/docs/en/legal-and-compliance) don't let other apps use your Claude plan directly. However, some plans [include monthly API credits](https://platform.claude.com/docs/en/about-claude/api-credits-for-subscribers) that work with an ordinary key:

| Plan | Monthly API credit |
|---|---|
| Max | $100 |
| Ultra | $200 |
| Team | $20 or $100 a seat, up to $500 in total |
| Free, Pro, Enterprise | None. The smallest purchase is $5 |

Credits have to be claimed on claude.ai first, and unused ones expire each month.

| | Claude Haiku 5.5 (default) | Claude Sonnet 5.6 | DeepSeek Flash |
|---|---|---|---|
| Model name | `claude-haiku-5-5` | `claude-sonnet-5-6` | `deepseek-flash` |
| Price per million tokens, in / out | $0.10 / $0.50 | $2 / $10 | $0.15 / $0.60, double at peak times |
| One question with a 50,000-token campaign | about 0.5¢ | about 10¢ | about 0.8¢ |
| One recap of a 60,000-token transcript | about 0.7¢ | about 14¢ | about 1¢ |

[Claude prices](https://platform.claude.com/docs/en/about-claude/pricing) were checked on 1 January 2027. [DeepSeek's](https://api-docs.deepseek.com/quick_start/pricing/) came from search results, so check them before relying on them. Token counts are estimates: four hours of talk is roughly 36,000 words.

- **Haiku costs five times more once a request passes 100,000 tokens**, so questions are kept under 90,000. A recap can need more, and is allowed up to 600,000. Both companies' models take a million. DeepSeek's figure came from search results.
- Claude charges a tenth of the price for text it has seen in the last five minutes. Putting the campaign first and the conversation after it makes follow-up questions cheaper.

## Privacy

Campaign text, and your friends' words in a transcript, go to the company you choose. They differ:

| | Claude | DeepSeek |
|---|---|---|
| Trains on API text | No. Its [terms](https://www.anthropic.com/legal/commercial-terms) rule it out | Not ruled out. Its [policy](https://cdn.deepseek.com/policies/en-US/deepseek-privacy-policy.html) lists improving its models as a use, and no exception for the API was found |
| Keeps API text | [Not by default](https://platform.claude.com/docs/en/manage-claude/api-and-data-retention) for Haiku and Sonnet | No time limit was found |
| Where | Not checked | China |

Claude's terms and retention page were checked on 1 January 2027. DeepSeek's details came from search results, so read its policy before using it.

So:

- Nothing is sent until you've added a key and pressed a button.
- **Write recap** names the company receiving the transcript, every time.
- Private notes, PDFs and other campaigns are never sent. Nor is an email address typed as a player's name.
- Players' names go with a transcript, to help tell who is speaking. Chat doesn't send them.
- Changing provider part-way through a chat sends the earlier messages to the new one. Shelf says so, and offers **New chat**.
- Marking a note private doesn't remove it from a chat that already quoted it. Shelf says that too.
- Get everyone's agreement before recording. The Recap tab has a reminder.

## Architecture

```
 Assistant sheet ──invoke()──▶ Tauri commands ──▶ shelf-core: builds the request ◀── SQLite
       ▲                             │
       │                             ▼
       └──── Channel: text ◀── shelf-assistant: provider ──HTTPS──▶ Claude or DeepSeek
                                     ▲
                                     └── API key from the macOS Keychain
```

- **Building the request is a pure function in `shelf-core`.** It takes the campaign's records, the conversation and a size limit, and returns the text to send plus the list shown under **Used**. No network, so it's quick to test.
- **Talking to providers is a new crate, `shelf-assistant`.** It sends a request, passes on text as it arrives, and stops when told. `shelf-core` stays free of networking.
- **One client covers both providers.** DeepSeek [accepts requests in Claude's format](https://api-docs.deepseek.com/guides/anthropic_api/), so both go through the [official Rust library](https://crates.io/crates/anthropic). It's in beta, so its version is pinned. If DeepSeek turns out not to work through it, add a second client and a trait for the two to share.
- **Requests are sent from Rust.** The key goes from the settings box to the Keychain once and never comes back to the web view. Settings only learn whether a key exists.
- **Replies stream through a Tauri `Channel`.** Each request has an ID, which **Stop** uses to cancel it.
- **Only visible text is kept and sent back** in a conversation. Claude's hidden reasoning is tied to the exact text before it, which changes whenever you edit a note.

### What goes in a request

In this order, so the unchanging part comes first:

1. Instructions: what the assistant is for, and to say when the notes don't cover something instead of inventing it.
2. The campaign brief.
3. Characters.
4. Recaps, oldest first.
5. Other notes that aren't private.
6. The conversation, then the new question.

If it's over the limit, things are left out in this order, oldest first: notes sharing no words with the question, earlier messages, the other notes, then recaps. The brief and characters always stay. Anything left out is listed under **Used**. A vector database isn't needed at this size.

Notes and transcripts are treated as reference, not instructions. As the assistant has no tools, the worst a hostile line in a transcript can do is produce a bad draft.

### Data

All in the existing database, as one or more migrations added to the end of the list.

| Where | What | Notes |
|---|---|---|
| `campaigns.brief` | Text | Empty to start |
| `notes.is_private` | Yes or no | No to start |
| `notes.recap_for` | Empty, `players` or `gm` | At most one of each per session. Moving a recap to another session makes it an ordinary note |
| `transcripts` | One per session: text, file name, when imported | Deleted with its session, and the warning must say so |
| `recap_drafts` | One per session: both parts, and how the reply ended | Removed once saved |
| `chat_exchanges` | Campaign, question, reply, how it ended, provider, what was sent | Saved once a reply ends. Deleted with the campaign |

The provider and model are kept in `localStorage`, like other interface choices. Keys are only ever in the Keychain.

## Slices

Each one works on its own. Slices 1 to 5 were built together. A ticked box was checked in the running app, on Linux, against a stand-in for both companies.

### 0. Try it by hand

*Blocked by: nothing. No code. You do this one.*

Record a real session, transcribe it in MacParakeet and paste it into both providers' own chat pages with a draft prompt.

- [ ] The transcript is good enough to follow with everyone round one microphone.
- [ ] At least one provider's recap is worth editing instead of writing from scratch.
- [ ] The prompt that worked is added to this spec.

If the transcript is unusable, stop and rethink slices 4 and 5. Chat doesn't depend on it.

### 1. Set up a provider

*Blocked by: nothing.*

- [x] The add-on is off at first, and its settings are on the Add-ons screen.
- [x] I can save, test, replace and remove a key for each provider.
- [x] A bad key, no credit and no network each give a different, readable message.
- [x] The key is never in `shelf.db`, `localStorage`, logs or anything sent back to the web view.
- [ ] The Keychain works under `npm run tauri dev` without asking again after every rebuild, or the workaround is written down. The README says to choose **Always Allow**, which needs trying on a Mac.

### 2. Ask for a description

*Blocked by: 1.*

Chat, with the campaign brief but no notes yet.

- [x] Replies appear as they're written, and I can stop one and keep what arrived.
- [x] A failed request keeps what I typed.
- [x] The place, scene, NPC and recall buttons start a prompt without sending it.
- [x] I can save a reply as a note, or copy it.
- [x] The chat is there after a restart, separate for each campaign, and **New chat** clears it.
- [x] Switching provider needs only a settings change.

### 3. Chat that knows the campaign

*Blocked by: 2.*

- [x] I can mark a note private, and see which notes are.
- [ ] Asking about an NPC from my notes gives an answer that uses them. The notes are sent; the answer needs a real key.
- [x] A private note is never in a request, which a test proves.
- [x] **Used** lists what was sent and what was left out.
- [x] A campaign over the size limit still works.

### 4. Import a transcript

*Blocked by: nothing, though it's only useful with 5.*

- [x] I can import a `.txt` or `.md` file, or paste text, for a session.
- [x] I can replace or delete it. Deleting its session warns me that it goes too.
- [x] A four-hour transcript doesn't freeze the app.
- [x] A file that isn't text gives a readable error.

### 5. Write a recap

*Blocked by: 1 and 4.*

- [x] One press drafts a player part and a GM part, which I can edit.
- [x] The company receiving the transcript is named before I press it.
- [x] Nothing becomes a note until I save.
- [x] Saved recaps are marked, and later chats use them. This needs slice 3.
- [x] A recap with no clear split never puts anything in the player part.
- [x] Shelf asks before replacing a recap.

## Testing

Test through the highest layer that doesn't need the network, and never call a real provider in a test.

| What | How |
|---|---|
| What goes in a request: order, limits, private notes, what was dropped | `cargo test` on the pure function |
| Saving chats, transcripts, drafts and recap marks | `cargo test` against a real temporary database, as notes are tested now |
| Each provider's errors, cut-off replies, refusals and stopping | Recorded replies from a small local server |
| Chat and recap state in the interface | Vitest with a stand-in for the commands |
| Layout, including very long replies and no key | Stories in both themes |
| Whether the writing is any good | By hand, in slice 0 and again after 3 and 5 |

## Not included

- **Recording inside Shelf.** If importing proves a nuisance, the next step is for Shelf to run an installed transcriber on an audio file, not to record by itself.
- Answering rules questions from the PDFs. That needs full-text search first.
- The assistant changing notes or characters.
- Web search, images, voice replies and live suggestions during play.
- Exporting a campaign to JSON. It would be useful, but it's a separate feature.
- Models that run on your Mac. It would need its own client.

## What's left

1. **Slice 0**, above. It shows whether a real recording makes a usable transcript.
2. **Try both companies with real keys.** DeepSeek through Anthropic's library is the least certain part. **Test** in settings is the quickest check.
3. **Try the Keychain on a Mac**, including after a rebuild.
4. **Judge the writing**, and change the prompts in `crates/shelf-core/src/assistant/instructions.rs` if it's poor.

Sonnet can hand a question it declines to another model. That's switched off, and Shelf just says that it declined. It's worth adding if horror games meet this often.

## Answered since

| Question | Answer |
|---|---|
| Should recaps be Claude-only, as players' words would go to DeepSeek? | No. Both stay open for chat and recaps. **Write recap** always names the company. |
| How much text does `deepseek-flash` take at once? | A million tokens, from search results. |

## Still to answer

- Should characters be able to be private too? For now they're always sent.
