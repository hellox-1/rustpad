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
        self.len_chars() == 0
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
        self.bump_revision();
        Ok(())
    }

    pub fn delete(&mut self, start: usize, end: usize) -> Result<String, BufferError> {
        self.validate_range(start, end)?;

        if start == end {
            return Ok(String::new());
        }

        let deleted = self.rope.slice(start..end).to_string();
        self.rope.remove(start..end);
        self.bump_revision();

        Ok(deleted)
    }

    pub fn replace(&mut self, start: usize, end: usize, text: &str) -> Result<String, BufferError> {
        self.validate_range(start, end)?;

        let removed = self.rope.slice(start..end).to_string();
        if removed == text {
            return Ok(removed);
        }

        if start != end {
            self.rope.remove(start..end);
        }

        if !text.is_empty() {
            self.rope.insert(start, text);
        }

        self.bump_revision();
        Ok(removed)
    }

    pub fn position_to_char(&self, position: Position) -> Result<usize, BufferError> {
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

    pub fn char_to_position(&self, offset: usize) -> Result<Position, BufferError> {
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

        if start > len {
            return Err(BufferError::InvalidOffset { offset: start, len });
        }

        if end > len {
            return Err(BufferError::InvalidOffset { offset: end, len });
        }

        Ok(())
    }

    fn bump_revision(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }
}
