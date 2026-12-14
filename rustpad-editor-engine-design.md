# RustPad --- Editor Engine Design and `rustpad-buffer` Implementation

**Project:** RustPad\
**Language:** Rust\
**GUI:** Iced\
**Text storage:** Ropey\
**Editing engine:** Custom\
**License:** MIT\
**Target:** Linux first, with a cross-platform architecture

------------------------------------------------------------------------

## 1. Project vision

RustPad is a native desktop text and code editor inspired by Notepad++,
with modern developer features. The goal is not to wrap an existing
editor widget and call it a new editor. RustPad will own its editing
engine, document model, command system, and rendering integration.

The GUI and editing engine must remain separate.

### Core engineering rule

`rustpad-buffer` and `rustpad-engine` must not depend on Iced or any
other GUI framework. The GUI consumes their public APIs.

This separation allows the engine to be tested independently,
benchmarked, and potentially reused by another frontend.

------------------------------------------------------------------------

## 2. Final technology decisions

  -----------------------------------------------------------------------
  Area                    Decision                Responsibility
  ----------------------- ----------------------- -----------------------
  Language                Rust                    Application and engine
                                                  implementation

  GUI                     Iced                    Desktop window, menus,
                                                  tabs, panels and input
                                                  integration

  Text storage            Ropey                   Rope-based document
                                                  storage

  Editing engine          Custom                  Cursor, selection,
                                                  commands and history

  Syntax parsing          Tree-sitter             Incremental syntax
                                                  parsing and
                                                  highlighting

  File watching           `notify`                Detect external file
                                                  changes

  Serialization           Serde                   Configuration and
                                                  metadata serialization

  Configuration           TOML                    User preferences and
                                                  themes

  Workspace metadata      SQLite (later)          Workspace and session
                                                  metadata

  Testing                 `cargo test`            Unit and integration
                                                  tests

  Benchmarking            Criterion (later)       Performance measurement
  -----------------------------------------------------------------------

Dependencies should be added only when their component is implemented.
Avoid building a large dependency surface on day one.

------------------------------------------------------------------------

## 3. High-level architecture

``` text
RustPad Desktop (Iced)
        |
        v
Application Controller
(commands, events, workspace, tabs)
        |
        v
rustpad-engine
(cursor, selection, history, editing commands)
        |
        v
rustpad-buffer
(document, text operations, positions)
        |
        v
Ropey
```

Additional components will integrate alongside the engine:

``` text
rustpad-syntax       Tree-sitter parsing and highlighting
rustpad-files        File I/O, encoding and file watching
rustpad-search       Find, replace and regular expressions
rustpad-lsp          Language Server Protocol client
rustpad-plugins      Extension API and plugin lifecycle
rustpad-config       Settings, themes and keybindings
rustpad-renderer     Iced custom editor widget and viewport rendering
```

### Proposed workspace

``` text
rustpad/
├── Cargo.toml
├── Cargo.lock
├── crates/
│   ├── rustpad-buffer/
│   ├── rustpad-engine/
│   ├── rustpad-renderer/
│   ├── rustpad-syntax/
│   ├── rustpad-files/
│   ├── rustpad-search/
│   ├── rustpad-lsp/
│   ├── rustpad-plugins/
│   └── rustpad-config/
├── src/
│   ├── main.rs
│   ├── app.rs
│   ├── message.rs
│   └── ui/
├── assets/
├── tests/
├── LICENSE
└── README.md
```

Create crates incrementally. The initial implementation only needs
`rustpad-buffer`.

------------------------------------------------------------------------

## 4. `rustpad-buffer` responsibilities

The buffer crate owns document text and text-coordinate conversion. It
does not own cursor state, selection state, undo/redo, syntax trees, or
GUI state.

### Initial public API

  API                      Purpose
  ------------------------ -----------------------------------------
  `Document::new()`        Create an empty document
  `Document::from_str()`   Create a document from text
  `insert()`               Insert text at a character offset
  `delete()`               Delete a character range
  `replace()`              Replace a character range
  `char_at()`              Read a character at an offset
  `line()`                 Retrieve a line
  `position_to_char()`     Convert line/column to character offset
  `char_to_position()`     Convert character offset to line/column
  `len_chars()`            Return character count
  `len_lines()`            Return line count
  `revision()`             Return document modification revision
  `to_string()`            Materialize the complete document text

### Coordinate conventions

The initial public editing coordinate is a **Unicode scalar-value (Rust
`char`) offset**, matching Ropey's character indexing.

A logical position is:

``` rust
pub struct Position {
    pub line: usize,
    pub column: usize,
}
```

-   Lines and columns are zero-based.
-   `column` counts Unicode scalar values, not bytes or displayed
    terminal columns.
-   A later layout layer will convert logical positions into visual
    columns and pixel coordinates.
-   UTF-8 byte offsets must not be confused with Ropey character
    offsets.
-   Grapheme-cluster-aware cursor movement can be added later using
    Unicode segmentation.

### Range conventions

Use half-open ranges: `start..end`.

-   `start` is included.
-   `end` is excluded.
-   Empty ranges are valid for insertion.
-   Reject reversed ranges and offsets outside the document.
-   Validate all input before mutating the rope.

### Error model

Prefer explicit errors over panics for public editing operations.

Suggested errors:

``` rust
pub enum BufferError {
    InvalidOffset { offset: usize, len: usize },
    InvalidRange { start: usize, end: usize },
    InvalidPosition { line: usize, column: usize },
}
```

The exact error representation can be refined during implementation.
Avoid silently clamping invalid user-supplied positions.

------------------------------------------------------------------------

## 5. Initial crate implementation

### Create the workspace

``` bash
mkdir rustpad
cd rustpad

cargo new --lib crates/rustpad-buffer
```

Create the root `Cargo.toml`:

``` toml
[workspace]
resolver = "2"
members = [
    "crates/rustpad-buffer",
]

[workspace.package]
edition = "2024"
license = "MIT"
version = "0.1.0"
```

In `crates/rustpad-buffer/Cargo.toml`:

``` toml
[package]
name = "rustpad-buffer"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
ropey = "1"
```

### Suggested source layout

``` text
crates/rustpad-buffer/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── document.rs
    ├── position.rs
    └── error.rs
```

### `position.rs`

``` rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Position {
    pub line: usize,
    pub column: usize,
}

impl Position {
    pub const fn new(line: usize, column: usize) -> Self {
        Self { line, column }
    }
}
```

### `error.rs`

``` rust
use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BufferError {
    InvalidOffset { offset: usize, len: usize },
    InvalidRange { start: usize, end: usize },
    InvalidPosition { line: usize, column: usize },
}

impl fmt::Display for BufferError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidOffset { offset, len } => {
                write!(f, "character offset {offset} is outside document length {len}")
            }
            Self::InvalidRange { start, end } => {
                write!(f, "invalid character range {start}..{end}")
            }
            Self::InvalidPosition { line, column } => {
                write!(f, "invalid document position ({line}, {column})")
            }
        }
    }
}

impl Error for BufferError {}
```

### `document.rs`

``` rust
use ropey::Rope;

use crate::{BufferError, Position};

#[derive(Debug, Clone)]
pub struct Document {
    rope: Rope,
    revision: u64,
}

impl Default for Document {
    fn default() -> Self {
        Self::new()
    }
}

impl Document {
    pub fn new() -> Self {
        Self {
            rope: Rope::new(),
            revision: 0,
        }
    }

    pub fn from_str(text: &str) -> Self {
        Self {
            rope: Rope::from_str(text),
            revision: 0,
        }
    }

    pub fn len_chars(&self) -> usize {
        self.rope.len_chars()
    }

    pub fn len_lines(&self) -> usize {
        self.rope.len_lines()
    }

    pub fn is_empty(&self) -> bool {
        self.rope.len_chars() == 0
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn to_string(&self) -> String {
        self.rope.to_string()
    }

    pub fn char_at(&self, offset: usize) -> Result<char, BufferError> {
        if offset >= self.len_chars() {
            return Err(BufferError::InvalidOffset {
                offset,
                len: self.len_chars(),
            });
        }

        Ok(self.rope.char(offset))
    }

    pub fn line(&self, line: usize) -> Result<String, BufferError> {
        if line >= self.len_lines() {
            return Err(BufferError::InvalidPosition { line, column: 0 });
        }

        Ok(self.rope.line(line).to_string())
    }

    pub fn insert(&mut self, offset: usize, text: &str) -> Result<(), BufferError> {
        if offset > self.len_chars() {
            return Err(BufferError::InvalidOffset {
                offset,
                len: self.len_chars(),
            });
        }

        if text.is_empty() {
            return Ok(());
        }

        self.rope.insert(offset, text);
        self.revision = self.revision.wrapping_add(1);
        Ok(())
    }

    pub fn delete(
        &mut self,
        start: usize,
        end: usize,
    ) -> Result<String, BufferError> {
        self.validate_range(start, end)?;

        if start == end {
            return Ok(String::new());
        }

        let deleted = self.rope.slice(start..end).to_string();
        self.rope.remove(start..end);
        self.revision = self.revision.wrapping_add(1);

        Ok(deleted)
    }

    pub fn replace(
        &mut self,
        start: usize,
        end: usize,
        text: &str,
    ) -> Result<String, BufferError> {
        self.validate_range(start, end)?;

        let removed = self.rope.slice(start..end).to_string();

        if start == end && text.is_empty() {
            return Ok(removed);
        }

        if start != end {
            self.rope.remove(start..end);
        }

        if !text.is_empty() {
            self.rope.insert(start, text);
        }

        self.revision = self.revision.wrapping_add(1);
        Ok(removed)
    }

    pub fn position_to_char(
        &self,
        position: Position,
    ) -> Result<usize, BufferError> {
        if position.line >= self.len_lines() {
            return Err(BufferError::InvalidPosition {
                line: position.line,
                column: position.column,
            });
        }

        let line_start = self.rope.line_to_char(position.line);
        let line_len = self.rope.line(position.line).len_chars();

        if position.column > line_len {
            return Err(BufferError::InvalidPosition {
                line: position.line,
                column: position.column,
            });
        }

        Ok(line_start + position.column)
    }

    pub fn char_to_position(
        &self,
        offset: usize,
    ) -> Result<Position, BufferError> {
        if offset > self.len_chars() {
            return Err(BufferError::InvalidOffset {
                offset,
                len: self.len_chars(),
            });
        }

        let line = self.rope.char_to_line(offset);
        let line_start = self.rope.line_to_char(line);

        Ok(Position::new(line, offset - line_start))
    }

    fn validate_range(&self, start: usize, end: usize) -> Result<(), BufferError> {
        let len = self.len_chars();

        if start > end {
            return Err(BufferError::InvalidRange { start, end });
        }

        if end > len {
            return Err(BufferError::InvalidOffset { offset: end, len });
        }

        Ok(())
    }
}
```

### `lib.rs`

``` rust
mod document;
mod error;
mod position;

pub use document::Document;
pub use error::BufferError;
pub use position::Position;
```

------------------------------------------------------------------------

## 6. Tests

Add tests in `crates/rustpad-buffer/src/document.rs` or in a separate
integration test file.

``` rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_empty_document() {
        let doc = Document::new();

        assert_eq!(doc.len_chars(), 0);
        assert!(doc.is_empty());
        assert_eq!(doc.revision(), 0);
    }

    #[test]
    fn creates_document_from_text() {
        let doc = Document::from_str("Hello Rust");

        assert_eq!(doc.len_chars(), 10);
        assert_eq!(doc.to_string(), "Hello Rust");
    }

    #[test]
    fn inserts_text() {
        let mut doc = Document::from_str("Hello");
        doc.insert(5, " Rust").unwrap();

        assert_eq!(doc.to_string(), "Hello Rust");
        assert_eq!(doc.revision(), 1);
    }

    #[test]
    fn deletes_text_and_returns_removed_content() {
        let mut doc = Document::from_str("Hello Rust");
        let removed = doc.delete(5, 10).unwrap();

        assert_eq!(removed, " Rust");
        assert_eq!(doc.to_string(), "Hello");
    }

    #[test]
    fn replaces_text() {
        let mut doc = Document::from_str("Hello Rust");
        let removed = doc.replace(6, 10, "World").unwrap();

        assert_eq!(removed, "Rust");
        assert_eq!(doc.to_string(), "Hello World");
    }

    #[test]
    fn handles_unicode() {
        let mut doc = Document::from_str("Hi 🦀");
        doc.insert(2, "Rust ").unwrap();

        assert_eq!(doc.to_string(), "HiRust  🦀");
    }

    #[test]
    fn converts_positions() {
        let doc = Document::from_str("Hello\nRust");

        let offset = doc.position_to_char(Position::new(1, 2)).unwrap();
        assert_eq!(offset, 8);

        let position = doc.char_to_position(8).unwrap();
        assert_eq!(position, Position::new(1, 2));
    }

    #[test]
    fn rejects_invalid_offset() {
        let mut doc = Document::from_str("Hello");

        assert!(doc.insert(100, "x").is_err());
    }

    #[test]
    fn rejects_reversed_range() {
        let mut doc = Document::from_str("Hello");

        assert!(doc.delete(4, 2).is_err());
        assert_eq!(doc.to_string(), "Hello");
    }

    #[test]
    fn empty_edit_does_not_increment_revision() {
        let mut doc = Document::new();

        doc.insert(0, "").unwrap();
        doc.delete(0, 0).unwrap();

        assert_eq!(doc.revision(), 0);
    }
}
```

**Important implementation note:** Treat the code above as a starter
implementation, not a fully audited engine. In particular, refine
line/column behavior for trailing newlines and decide whether logical
columns may address the newline character. Add explicit tests for empty
documents, CRLF, trailing newlines, Unicode and boundary offsets before
relying on this API in the GUI.

------------------------------------------------------------------------

## 7. Build and test

From the workspace root:

``` bash
cargo fmt --all
cargo check -p rustpad-buffer
cargo test -p rustpad-buffer
```

Run tests with output:

``` bash
cargo test -p rustpad-buffer -- --nocapture
```

------------------------------------------------------------------------

## 8. Definition of done for M1

-   [ ] Cargo workspace builds.
-   [ ] `rustpad-buffer` compiles independently.
-   [ ] Empty and non-empty documents work.
-   [ ] Insert, delete and replace work.
-   [ ] Invalid offsets and ranges return errors.
-   [ ] Unicode text works.
-   [ ] Line/column conversions have documented semantics.
-   [ ] Revision increments only on actual mutations.
-   [ ] Unit tests pass.

------------------------------------------------------------------------

## 9. What comes next

After the buffer is stable, implement `rustpad-engine`:

``` text
rustpad-engine/
├── src/
│   ├── lib.rs
│   ├── cursor.rs
│   ├── selection.rs
│   ├── history.rs
│   ├── transaction.rs
│   └── commands.rs
└── tests/
```

Its responsibilities will include:

1.  Cursor movement by character, word and line.
2.  Selection ranges and extension.
3.  Multiple cursors.
4.  Edit transactions.
5.  Undo and redo.
6.  Keyboard editing commands.
7.  Command grouping for natural undo behavior.

Only after those APIs are stable should the Iced custom editor widget
consume them.

------------------------------------------------------------------------

## 10. Project principles

1.  Keep the core independent of the GUI.
2.  Avoid premature optimization; benchmark representative workloads.
3.  Test Unicode and line-ending behavior from the beginning.
4.  Never silently corrupt text on failed operations.
5.  Keep file I/O outside the synchronous editing hot path.
6.  Use incremental parsing and viewport-based rendering.
7.  Treat large-file support as an explicit design requirement.
8.  Prefer small, independently testable Rust crates.

**RustPad's first engineering objective is not to look like Notepad++.
It is to become a reliable text engine that can eventually power a
Notepad++-class editor.**

------------------------------------------------------------------------

## 11. Linux AppImage updates

The desktop app checks the latest stable GitHub Release for
`hellox-1/rustpad` at startup and can check again from the status bar.
The release must include one Linux `.AppImage` asset for the target
architecture. Give architecture-specific assets names containing
`x86_64`/`amd64` or `aarch64`/`arm64`; a single architecture-neutral
AppImage is also accepted. GitHub's SHA-256 asset digest is used for
verification. If GitHub does not provide one, publish a matching
`<asset-name>.sha256` sidecar.

The updater stages downloads beside the installed AppImage, verifies
their size and checksum, then waits for the user's install confirmation.
It launches the updated AppImage without closing the current window so
unsaved work in the old window is not discarded. Updates can only be
installed when RustPad was launched from an AppImage.

The `.github/workflows/release.yml` workflow builds and publishes the
AppImage when a `v*` tag is pushed. It requires the tag version to match
the root package version in `Cargo.toml`.

To publish the first version, push the current source and tag `v0.1.0`.
To test updating, install that release, bump the workspace package
version to `0.1.1`, commit the change, then push tag `v0.1.1`. Opening
the installed `0.1.0` AppImage should show `0.1.1` in the status bar.
