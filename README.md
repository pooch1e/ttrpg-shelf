# ttrpg-shelf

> ⚠️ **Personal project.** Expect rough edges and half-built features. It is not production software.

ttrpg-shelf is a desktop app for browsing, organising and reading a tabletop RPG PDF collection. It works with big, image-heavy rulebooks of 300 MB or more.

## MVP goals

- Point the app at one or more local folders (for example a Google Drive sync folder). Your files are never moved or modified.
- Read PDFs smoothly: streaming, zoom, an outline sidebar, and remembering your last page.
- Tag, sort, filter, and group books into nested collections.

Stretch goals: cover thumbnails, full-text search, highlights and notes, GM tools (dice rollers…), and cloud storage on Cloudflare R2 with a mobile PWA.

## Stack

- **[Tauri 2](https://tauri.app)**: the Rust backend and desktop shell.
- **SvelteKit + TypeScript**: the UI, built as a static single-page app.
- **[pdf.js](https://mozilla.github.io/pdf.js/)**: PDF rendering.
- **SQLite via rusqlite**: tags, collections, reading state, campaigns, notes, characters, chats and recaps.
- **Claude or DeepSeek**, with your own API key: the optional assistant.

For the reasoning behind these choices, see [`docs/architecture.md`](docs/architecture.md).

## Layout

```
crates/shelf-core/        Rust library: file identity, scanning, catalogue (no Tauri)
crates/shelf-assistant/   Rust library: Claude and DeepSeek, and your keys for them
src-tauri/                Tauri app: commands, state, file streaming
src/                      SvelteKit frontend
  lib/ui/                 Component library, with stories
  lib/styles/             Design tokens for light and dark
.storybook/               Storybook setup
docs/                     Architecture notes, design system and research
```

## Running

You need [Rust](https://rustup.rs), Node 22.17+, and the [Tauri prerequisites](https://tauri.app/start/prerequisites/).

```sh
npm install
npm run tauri dev          # launch the desktop app
cargo test -p shelf-core   # fast core-library tests
cargo test -p shelf-assistant   # the assistant's provider code, with no network
npm test                   # frontend tests, including colour contrast
npm run storybook          # component library and design docs, on port 6006
```

## Using it

1. Click **Add folder** and pick one or more folders of PDFs. They're scanned straight away, and again each time the app launches.
2. Click a book's title (or double-click its row) to open it. Sort the list, filter by title, and use the sidebar to browse collections or filter by tags (match all or any).
3. Select books (click, ⌘-click or shift-click) to tag them or add them to collections in the panel on the right. Each folder becomes a collection on its first scan; after that, collections are yours to rearrange.
4. Books whose files disappear show up under **Missing**. They come back with their tags if the file returns, or you can forget them.
5. In the reader, use the outline sidebar, the page box, and zoom (⌘+ / ⌘− / ⌘0 to fit the width). Your page is saved as you read.
6. Press **⌘D**, or the dice button in the top right corner, to open the dice roller in a sheet on the right. Use the quick buttons, Adv/Dis, or type notation like `2d6+3`, `4d6kh3` (keep highest 3), `2d20kl1` (keep lowest) or `d%`. Click a past roll to roll it again.
7. Click the puzzle piece in the top right corner to turn add-ons, such as the dice roller, on or off. An add-on that's off loses its button and shortcut but keeps its data.
8. Press **⌘J** for notes. Create a campaign, add its sessions, and write Markdown notes for either. Notes save as you type, and the campaign you picked is remembered.
9. Press **⌘K** for the campaign's characters. Give each one whatever stats and sections its game needs, or duplicate one to reuse its layout. The **Initiative** tab runs a fight: add the party and any monsters, type scores or dice like `d20+2`, and step through turns. It's still there after a restart.
10. Turn on **Assistant** under the puzzle piece, add a Claude or DeepSeek API key in its settings, then press **⌘I**. It's optional, and nothing is sent until you press Send or Write recap. See the [spec](docs/specs/assistant.md#privacy) for what each company does with your text.
    - **Chat** describes places, scenes and NPCs, and answers questions about the active campaign. It gets your brief, characters, recaps and notes, except notes you switch to **Private**.
    - **Recap** turns a session's transcript into a part for players and a part for you. Record and transcribe the session in another app, such as [MacParakeet](https://github.com/moona3k/macparakeet), then import the text.

Your API keys are kept in the macOS Keychain. macOS may ask for permission to read them again after the app is rebuilt: choose **Always Allow**.

The catalogue lives in `~/Library/Application Support/dev.pooch1e.ttrpgshelf/shelf.db`.

## Design

Shelf's interface builds on Obsidian's design system, with tag colours from Notion and its own accent colour. See [`docs/design-system`](docs/design-system/README.md) for the tokens, the comparison and the sources. This is a non-commercial learning project and isn't affiliated with either company.

## License

MIT
