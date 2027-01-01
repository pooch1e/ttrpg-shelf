# Architecture & decisions

These decisions came out of a design grilling session in December 2026. Each one lists its reason, so we can tell later whether that reason still holds.

## Shape

```
ttrpg-shelf/
├── Cargo.toml                Cargo workspace root
├── crates/shelf-core/        Pure Rust library: identity, scanning, catalogue (no Tauri)
├── crates/shelf-assistant/   Claude and DeepSeek, and your keys for them (no Tauri)
├── src-tauri/                Tauri 2 desktop shell: commands, app state, file streaming
└── src/                      SvelteKit (static SPA) frontend, with pdf.js as the reader
```

```
 Svelte UI ──invoke()──▶ Tauri commands ──▶ shelf-core ──▶ SQLite (app data dir)
     │                                          │
     └── pdf.js ◀── byte ranges (read_book_range) ◀┴── linked library folders (read-only)

 Assistant ──invoke()──▶ Tauri commands ──▶ shelf-core: builds the request
     ▲                        │
     └── Channel: text ◀── shelf-assistant ──HTTPS──▶ Claude or DeepSeek
```

## Decisions

| # | Decision | Why |
|---|----------|-----|
| 1 | **Tauri 2**: a Rust backend with a web frontend. | Rust has no mature native PDF viewer, but pdf.js is excellent. The web frontend also makes the PWA stretch goal realistic. |
| 2 | **SvelteKit + TypeScript** with `adapter-static` (SPA). Plain CSS, with no third-party component kit. | This is the Tauri-recommended setup. The UI is small enough that a kit would be more weight than help. |
| 3 | **A separate `shelf-core` crate** with no Tauri dependency. | Tests compile in seconds instead of minutes. The R2 backend and the PWA server can reuse it later. |
| 4 | **Linked library**: the app reads one or more root folders in place and never copies, moves or edits PDFs. | Your Drive stays as it is, and there's no duplicated storage. |
| 5 | **PDFs are streamed to pdf.js** in byte ranges, never loaded whole into memory or sent over IPC whole. pdf.js uses a `PDFDataRangeTransport` that calls the `read_book_range` command, which returns raw bytes. | 300 MB files would freeze the app. pdf.js fetches only the ranges it needs. A command avoids the CORS and per-platform URL quirks of a custom URL scheme. |
| 6 | **rusqlite** (synchronous, bundled SQLite in WAL mode) plus `rusqlite_migration`. Rescans use their own connection and only take the write lock after hashing. | A few thousand rows don't need async database calls, and a long scan never blocks saving your page. |
| 7 | **File identity = BLAKE3(size, first 1 MB, last 1 MB)**, or the whole file if it's ≤ 2 MB. Unchanged files (same path, size and mtime) reuse their stored ID on rescan. | It's fast on a 10 GB library and survives renames. Skipping re-hashing avoids forcing online-only Drive files to download. A change in the middle of a large file isn't detected, and we accept that. |
| 8 | **Tags** are flat, case-insensitive and many-to-many; a tag no longer on any book is deleted. **Collections** are nested and many-to-many; deleting one keeps its books and moves its subcollections up a level. | One book can be `mothership` + `adventure` and also live in several collections. Deleting a collection should never lose books or a whole subtree by accident. |
| 9 | **The first scan turns the folder structure into a collection tree**, one way only. Each root becomes a top-level collection named after its folder, with subfolders nested beneath. Collections remember their source folder, so re-adding a root reuses its tree. | You start out organised, and the app never writes back to Drive. |
| 10 | **Rescan on launch and from a button.** There's no file watcher. | Watchers on Drive-synced folders are unreliable. |
| 11 | **Missing files are marked missing, not deleted**, and are reattached by ID when they reappear. A missing book can be forgotten for good from the Missing view. | Moving files around on Drive never loses your tags. |
| 12 | **Sort** by title, date added, last opened or size. **Filter** by tags (match all or any), collection, or title text. | Tags replace structured fields like "system" and "publisher" for now. |
| 13 | **macOS only**, run with `npm run tauri dev`. There's no CI or packaged builds yet. | Keep the MVP small. |
| 14 | **A storage trait sits between the catalogue and the bytes.** It starts with a `LocalFolder` implementation. | Cloudflare R2 (10 GB free, no download fees) can plug in later for the PWA. |
| 15 | **GM tools live in the frontend.** The dice roller is pure TypeScript (`src/lib/dice.ts`, tested with Vitest) using `crypto.getRandomValues` with rejection sampling; its history is kept in `localStorage`, not SQLite. | It's UI state with no need for Rust or IPC, it runs unchanged in the future PWA, and roll history isn't worth a database migration. |
| 16 | **Shelf has its own design system**, built on Obsidian's structure with Notion's tag colours. Tokens are in `src/lib/styles/tokens.css`, components in `src/lib/ui`, and Storybook documents both. See [`design-system/`](design-system/README.md). | Every screen shares one look in light and dark, and contrast is tested. Obsidian is a dense, sidebar-led desktop app like this one, so its sizes fit with few changes. |
| 17 | **Tag colours are worked out from the tag's name**, not stored. | Every tag is coloured from the start with no migration or colour picker. Renaming a tag can change its colour, and we accept that. |
| 18 | **Add-ons are modules**: each has a button in the window's top right corner and opens in a sheet docked on the right. They're listed in `src/lib/modules.ts`, and one is open at a time. | The sheet opens where you clicked, as in Obsidian, and moves the page over instead of covering it. A new tool needs a component and one entry in the list. |
| 19 | **Modules can be turned off** in the Add-ons screen, which opens in the same sheet but isn't a module itself, so it's always there. Choices are kept in `localStorage`, and only for modules someone has switched. It covers modules that ship with the app, not ones made by other people. | The corner shows only what you use. Saving only real choices means a module added later follows its own default. Running other people's code would first need a plugin format, permissions and sandboxing. |
| 20 | **Campaigns, sessions and notes live in the catalogue database.** A note belongs to a campaign and optionally one of its sessions; deleting a session moves its notes to the campaign, and deleting a campaign deletes everything in it. Which campaign is active is kept in `localStorage`. | Notes aren't disposable like dice history. Every campaign module shares one set of campaigns. The active one is interface state, like the theme. |
| 21 | **Text saves on every keystroke**, with no delay and no Save button (`src/lib/saver.ts`, wrapped for editors by `src/lib/autosave.svelte.ts`). Changes made during a save are combined into one that follows it, and loading waits for saves to finish. | A delay would lose the last words when the sheet closes or the app quits. Combining them means a slow write never builds up a queue. |
| 22 | **Characters have no built-in rules.** Stats are label and value pairs and sections are titled text, all defined by you and stored as JSON in the character's row. Duplicating a character is how you reuse a layout. | It fits D&D and Mothership equally well, with no system templates to maintain. A character is always loaded and saved whole, so separate tables for its fields would add work for no benefit. |
| 23 | **Each campaign has one encounter**, saved whole after every change. The rules for order, ties and rounds are pure TypeScript (`src/lib/initiative.ts`). It's a tab in the Characters module and can roll dice itself. | Closing a module removes it from the page, so the encounter has to live elsewhere. Rolling there means it rarely needs the dice roller on screen too. |
| 24 | **The assistant's requests are built by pure functions in `shelf-core`** and sent by a separate crate, `shelf-assistant`. Private notes are removed in one place, before anything else looks at the campaign. | What leaves your Mac is decided by code that tests can check without a network. `shelf-core` stays free of networking. |
| 25 | **One client covers Claude and DeepSeek**, using Anthropic's Rust library with a different address, and there's no provider trait. The library is in beta, so its version is pinned. | DeepSeek accepts requests in Claude's format. A trait with one implementation would only add a layer; add it when a provider needs a second client. |
| 26 | **API keys are kept in the macOS Keychain** and read once each time the app runs. No command gives one back to the web view, and the library's logging is left out of the build. | A key is worth money, so it mustn't be in the database, `localStorage` or a log. Reading it once means macOS asks for permission once for each key, not with every question. |
| 27 | **A chat is saved as questions with their replies**, and only when a reply ends. A question that fails goes back in the box. | There's never half a pair to clean up. Each reply keeps how it ended, who wrote it and what it was given. |
| 28 | **A running reply belongs to its campaign or session, not to the sheet** (`src/lib/assistant`). Deleting the campaign or session stops it. | Looking at a note shouldn't cost you a reply. SQLite reuses IDs, so a late reply could otherwise land in a new campaign. |
| 29 | **A recap that isn't clearly in two parts goes entirely to the GM.** | A spoiler in the players' part can't be taken back. Moving text across by hand takes a moment. |

## Roadmap

**Slice 1: open and read** ✅
- Choose root folder(s), scan them, show the books in a sortable list, open one in the pdf.js reader.
- The reader has continuous scroll, zoom, fit to width, jump to page, an outline sidebar, and remembers your last page.

**Slice 2: organise** ✅
- Tags, nested collections, the collection tree built from folders on first scan, filters, and handling for missing files.

**GM tools: dice roller** ✅
- A module in the right-hand sheet (⌘D) with quick dice, advantage/disadvantage, dice notation with keep highest/lowest, and roll history. The dice spin in 3D with no 3D library: `src/lib/dice-3d.ts` works out the geometry and `src/lib/dice-render.ts` paints it on a canvas.

**Add-on manager** ✅
- An Add-ons screen in the right-hand sheet that lists every module with a switch, and has room for a module's own settings.

**Notes** ✅
- Campaigns, with numbered and dated sessions, shared by every module that needs them.
- A module in the right-hand sheet (⌘J) for plain-text Markdown notes, filtered by session or text.

**Characters** ✅
- A module in the right-hand sheet (⌘K) for player characters with free-form stats, sections and linked notes, and an initiative tracker.

**Assistant** ✅
- A module in the right-hand sheet (⌘I) for chat that knows the campaign, and recaps written from a transcript, through Claude or DeepSeek. See the [spec](specs/assistant.md).
- Still to do: try a real recording, and both companies with real keys.

**Stretch goals**
- Game invitations through Google Calendar. See the [spec](specs/game-invitations.md).
- Cover thumbnails (drawn by pdf.js, cached on disk by Rust).
- Full-text search.
- Highlights and notes on PDF pages.
- R2 storage and a PWA for mobile, with lossy PDF compression as an option at that point.
