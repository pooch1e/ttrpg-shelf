# Brief 01 — File identity (`file_id`)

> **Status:** you start with 11 failing tests. That is the expected starting point (red). Your job is to make them pass (green).

```sh
cargo test -p shelf-core
```

## Why this exists

Your tags and collections are stored in SQLite and linked to a book by an ID. If that ID were the file path, renaming `Mothership.pdf` to `Mothership Core 1e.pdf` on Drive would lose all your tags. If the ID were a hash of the whole file, the first scan would read all 10 GB, which takes minutes.

The compromise is to hash the file **size** plus its **first and last 1 MB**. That's fast, it survives renames and moves, and it's unique enough for a personal library.

## What to build

`crates/shelf-core/src/hash.rs`. Replace the `todo!()` body of:

```rust
pub fn file_id(path: &Path) -> io::Result<String>
```

The recipe (the tests check it exactly):

1. Open the file. Get its size in bytes as a `u64`.
2. Make a `blake3::Hasher`. Feed it the size as 8 little-endian bytes.
3. If `size <= 2 * CHUNK`, feed it the **whole file**. Otherwise feed it the first `CHUNK` bytes and then the last `CHUNK` bytes.
4. Return the finished hash as a lowercase hex `String`.

Don't change the tests. Do read them: they are the spec.

## Rust concepts you'll meet

### `&Path`: borrowing
`path: &Path` means "I'm lending you a path to look at. You don't own it." The caller keeps ownership. `&` is Rust's **borrow**, and most function arguments that you only read are borrows. `Path` is to `PathBuf` what `&str` is to `String`: the borrowed view versus the owned value.

### `io::Result<T>` and the `?` operator
Anything that touches the disk can fail, so it returns `Result<T, io::Error>`. `io::Result<T>` is shorthand for that. Rust has no exceptions. Inside a function that returns `Result`, putting `?` after a call means "if this is an error, return it to my caller right now; otherwise unwrap the value":

```rust
let file = File::open(path)?; // file: File, or we return the io::Error early
```

The test `missing_file_is_a_not_found_error` passes automatically once you use `?` on `File::open`.

At the end, wrap your success value as `Ok(the_string)`.

### `mut`: mutability is opt-in
Variables can't be changed unless you declare them `let mut`. Reading a file moves its internal cursor forward, so the `File` must be `mut`. Feeding a hasher changes it, so the hasher must be `mut` too.

### Traits: `Read` and `Seek`
`File` gets `read_exact`, `read_to_end` and `seek` from **traits**, which are like interfaces. A trait's methods are only callable when the trait is in scope:

```rust
use std::io::{Read, Seek, SeekFrom};
```

If you see "no method named `read_exact` found", the fix is that import.

### Byte buffers: `Vec<u8>` and `&[u8]`
- `vec![0u8; n]` makes a zero-filled, owned buffer of `n` bytes.
- `file.read_exact(&mut buf)?` fills the **whole** buffer or errors.
- `file.read_to_end(&mut buf)?` appends everything remaining to the buffer.
- `hasher.update(&buf)` takes `&[u8]`, a borrowed slice of bytes. `&Vec<u8>` turns into one automatically.

### Number types and casting
`CHUNK` is a `u64`. Buffer sizes are `usize`. `SeekFrom::End` takes an `i64`, which is negative because it counts back from the end. Rust never converts between number types silently, so you write `as`:

```rust
CHUNK as usize
-(CHUNK as i64)
```

## Hints (open only when stuck)

<details><summary>Hint 1: getting the size</summary>

`file.metadata()?.len()` returns a `u64`.
</details>

<details><summary>Hint 2: size as bytes</summary>

`size.to_le_bytes()` returns `[u8; 8]`. Pass a reference to it: `hasher.update(&size.to_le_bytes());`
</details>

<details><summary>Hint 3: reading the tail</summary>

After reading the head, move the cursor with `file.seek(SeekFrom::End(-(CHUNK as i64)))?;`, then `read_exact` into the same buffer again. You can reuse the buffer.
</details>

<details><summary>Hint 4: finishing</summary>

`hasher.finalize()` returns a `blake3::Hash`. Call `.to_hex()` on it, then `.to_string()`.
</details>

## Done when

- `cargo test -p shelf-core` shows `11 passed`.
- `cargo clippy -p shelf-core` has nothing to say. Clippy is Rust's linter, and it's a good teacher.
- You've deleted the `let _ = path;` line. It only exists to keep the stub compiling without warnings.

Then ask Claude for a review. Expect questions like "why `read_exact` and not `read`?"
