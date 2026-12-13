# ttrpg-shelf

> ⚠️ **Test / learning project.** I'm using this to learn Rust while building something I'll actually use. Expect rough edges, half-built features, and code written by someone learning the language. It is not production software.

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
- **SQLite via rusqlite**: tags, collections and reading state.

For the reasoning behind these choices, see [`docs/architecture.md`](docs/architecture.md).

## Layout

```
crates/shelf-core/   Rust library: file identity, scanning, catalogue (no Tauri)
src-tauri/           Tauri app: commands, state, file streaming
src/                 SvelteKit frontend
docs/                Architecture notes and learning briefs
```

## Running

You need [Rust](https://rustup.rs), Node 20+, and the [Tauri prerequisites](https://tauri.app/start/prerequisites/).

```sh
npm install
npm run tauri dev          # launch the desktop app
cargo test -p shelf-core   # fast core-library tests
```

## Learning briefs

The core library is written exercise by exercise. Each brief in [`docs/briefs/`](docs/briefs/) explains the Rust concepts involved and comes with failing tests to turn green.

## License

MIT
