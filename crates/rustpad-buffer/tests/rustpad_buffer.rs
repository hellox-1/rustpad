use rustpad_buffer::{Document, Position};

#[test]
fn creates_empty_document() {
    let doc = Document::new();

    assert_eq!(doc.len_chars(), 0);
    assert!(doc.is_empty());
    assert_eq!(doc.revision(), 0);
    assert_eq!(doc.len_lines(), 1);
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
    assert_eq!(doc.revision(), 1);
}

#[test]
fn replaces_text() {
    let mut doc = Document::from_str("Hello Rust");
    let removed = doc.replace(6, 10, "World").unwrap();

    assert_eq!(removed, "Rust");
    assert_eq!(doc.to_string(), "Hello World");
    assert_eq!(doc.revision(), 1);
}

#[test]
fn handles_unicode_character_offsets() {
    let mut doc = Document::from_str("Hi 🦀!");
    doc.insert(3, "Rust ").unwrap();

    assert_eq!(doc.to_string(), "Hi Rust 🦀!");
    assert_eq!(doc.char_at(8).unwrap(), '🦀');
}

#[test]
fn converts_positions() {
    let doc = Document::from_str("Hello\nRust");

    let offset = doc.position_to_char(Position::new(1, 2)).unwrap();
    assert_eq!(offset, 8);
    assert_eq!(doc.char_to_position(8).unwrap(), Position::new(1, 2));
}

#[test]
fn handles_trailing_newline_positions() {
    let doc = Document::from_str("Hi\n");

    assert_eq!(doc.len_lines(), 2);
    assert_eq!(
        doc.position_to_char(Position::new(1, 0)).unwrap(),
        doc.len_chars()
    );
    assert_eq!(
        doc.char_to_position(doc.len_chars()).unwrap(),
        Position::new(1, 0)
    );
}

#[test]
fn handles_crlf_document() {
    let doc = Document::from_str("one\r\ntwo");

    assert_eq!(doc.len_lines(), 2);
    assert_eq!(doc.position_to_char(Position::new(1, 2)).unwrap(), 7);
    assert_eq!(doc.char_to_position(7).unwrap(), Position::new(1, 2));
}

#[test]
fn rejects_invalid_offset() {
    let mut doc = Document::from_str("Hello");

    assert!(doc.insert(100, "x").is_err());
    assert!(doc.char_at(5).is_err());
    assert_eq!(doc.to_string(), "Hello");
}

#[test]
fn rejects_invalid_ranges_and_positions() {
    let mut doc = Document::from_str("Hello");

    assert!(doc.delete(4, 2).is_err());
    assert!(doc.replace(0, 100, "x").is_err());
    assert!(doc.position_to_char(Position::new(1, 0)).is_err());
    assert_eq!(doc.to_string(), "Hello");
}

#[test]
fn empty_edits_do_not_increment_revision() {
    let mut doc = Document::new();

    doc.insert(0, "").unwrap();
    doc.delete(0, 0).unwrap();
    doc.replace(0, 0, "").unwrap();
    assert_eq!(doc.revision(), 0);

    doc.insert(0, "x").unwrap();
    doc.replace(0, 1, "x").unwrap();
    assert_eq!(doc.revision(), 1);
}
