//! JSON columns — for lists that are only ever read and written whole.

use rusqlite::Row;
use rusqlite::types::Type;

/// Reads a column that holds JSON.
pub(super) fn json_column<T: serde::de::DeserializeOwned>(
    row: &Row,
    index: usize,
) -> rusqlite::Result<T> {
    serde_json::from_str(&row.get::<_, String>(index)?)
        .map_err(|error| rusqlite::Error::FromSqlConversionFailure(index, Type::Text, error.into()))
}
