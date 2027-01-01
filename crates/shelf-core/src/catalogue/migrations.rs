//! The database schema, as the list of steps that built it.

use rusqlite_migration::M;

/// Append new migrations to the end; never edit one that has shipped, because
/// existing databases record how many they have already applied.
pub(super) const MIGRATIONS: &[M<'static>] = &[
    M::up(
        "CREATE TABLE roots (
        id       INTEGER PRIMARY KEY,
        path     TEXT    NOT NULL UNIQUE,
        added_at INTEGER NOT NULL
    );
    CREATE TABLE books (
        id             TEXT    PRIMARY KEY,
        root_id        INTEGER REFERENCES roots(id) ON DELETE SET NULL,
        path           TEXT    NOT NULL,
        title          TEXT    NOT NULL,
        size           INTEGER NOT NULL,
        mtime          INTEGER NOT NULL,
        added_at       INTEGER NOT NULL,
        last_opened_at INTEGER,
        last_page      INTEGER,
        missing        INTEGER NOT NULL DEFAULT 0
    );
    CREATE INDEX books_path ON books(path);",
    ),
    M::up(
        "CREATE TABLE tags (
        id   INTEGER PRIMARY KEY,
        name TEXT    NOT NULL UNIQUE COLLATE NOCASE
    );
    CREATE TABLE book_tags (
        book_id TEXT    NOT NULL REFERENCES books(id) ON DELETE CASCADE,
        tag_id  INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
        PRIMARY KEY (book_id, tag_id)
    );
    CREATE INDEX book_tags_tag ON book_tags(tag_id);
    CREATE TABLE collections (
        id          INTEGER PRIMARY KEY,
        parent_id   INTEGER REFERENCES collections(id) ON DELETE CASCADE,
        name        TEXT    NOT NULL,
        source_path TEXT    UNIQUE
    );
    CREATE TABLE book_collections (
        book_id       TEXT    NOT NULL REFERENCES books(id) ON DELETE CASCADE,
        collection_id INTEGER NOT NULL REFERENCES collections(id) ON DELETE CASCADE,
        PRIMARY KEY (book_id, collection_id)
    );
    CREATE INDEX book_collections_collection ON book_collections(collection_id);
    ALTER TABLE roots ADD COLUMN tree_built_at INTEGER;",
    ),
    M::up(
        "CREATE TABLE campaigns (
        id   INTEGER PRIMARY KEY,
        name TEXT    NOT NULL
    );
    CREATE TABLE sessions (
        id          INTEGER PRIMARY KEY,
        campaign_id INTEGER NOT NULL REFERENCES campaigns(id) ON DELETE CASCADE,
        number      INTEGER NOT NULL,
        date        TEXT    NOT NULL,
        title       TEXT    NOT NULL
    );
    CREATE INDEX sessions_campaign ON sessions(campaign_id);
    CREATE TABLE notes (
        id          INTEGER PRIMARY KEY,
        campaign_id INTEGER NOT NULL REFERENCES campaigns(id) ON DELETE CASCADE,
        session_id  INTEGER REFERENCES sessions(id) ON DELETE SET NULL,
        title       TEXT    NOT NULL,
        body        TEXT    NOT NULL,
        updated_at  INTEGER NOT NULL
    );
    CREATE INDEX notes_campaign ON notes(campaign_id, updated_at);
    CREATE INDEX notes_session ON notes(session_id);",
    ),
    // AUTOINCREMENT, because encounters refer to characters by id from inside
    // their JSON, where a reused id would point at the wrong character.
    M::up(
        "CREATE TABLE characters (
        id          INTEGER PRIMARY KEY AUTOINCREMENT,
        campaign_id INTEGER NOT NULL REFERENCES campaigns(id) ON DELETE CASCADE,
        name        TEXT    NOT NULL,
        player      TEXT    NOT NULL,
        stats       TEXT    NOT NULL,
        sections    TEXT    NOT NULL
    );
    CREATE INDEX characters_campaign ON characters(campaign_id);
    CREATE TABLE encounters (
        campaign_id INTEGER PRIMARY KEY REFERENCES campaigns(id) ON DELETE CASCADE,
        state       TEXT    NOT NULL
    );
    ALTER TABLE notes ADD COLUMN
        character_id INTEGER REFERENCES characters(id) ON DELETE SET NULL;
    CREATE INDEX notes_character ON notes(character_id);",
    ),
    M::up(
        "ALTER TABLE campaigns ADD COLUMN brief TEXT NOT NULL DEFAULT '';
    ALTER TABLE notes ADD COLUMN is_private INTEGER NOT NULL DEFAULT 0;
    ALTER TABLE notes ADD COLUMN recap_for TEXT CHECK (recap_for IN ('players', 'gm'));
    CREATE UNIQUE INDEX notes_recap ON notes(session_id, recap_for)
        WHERE recap_for IS NOT NULL;
    CREATE TABLE chat_exchanges (
        id          INTEGER PRIMARY KEY,
        campaign_id INTEGER NOT NULL REFERENCES campaigns(id) ON DELETE CASCADE,
        question    TEXT    NOT NULL,
        reply       TEXT    NOT NULL,
        ending      TEXT    NOT NULL,
        provider    TEXT    NOT NULL,
        sources     TEXT    NOT NULL,
        created_at  INTEGER NOT NULL
    );
    CREATE INDEX chat_exchanges_campaign ON chat_exchanges(campaign_id);
    CREATE TABLE transcripts (
        session_id  INTEGER PRIMARY KEY REFERENCES sessions(id) ON DELETE CASCADE,
        file_name   TEXT    NOT NULL,
        text        TEXT    NOT NULL,
        word_count  INTEGER NOT NULL,
        imported_at INTEGER NOT NULL
    );
    CREATE TABLE recap_drafts (
        session_id INTEGER PRIMARY KEY REFERENCES sessions(id) ON DELETE CASCADE,
        players    TEXT    NOT NULL,
        gm         TEXT    NOT NULL,
        ending     TEXT    NOT NULL
    );",
    ),
];

#[cfg(test)]
mod tests;
