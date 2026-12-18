// Copyright 2026 Herath M W I Herath. SPDX-License-Identifier: AGPL-3.0-or-later

//! What the text area shows and changes. The document is in the core. Here is only the core's last answer to
//! `show`, and every change is a command to the core.

use crate::core::{self, Core};
use eframe::egui::TextBuffer;
use eframe::egui::text::CharIndex;
use std::any::TypeId;
use std::cell::RefCell;
use std::ops::Range;
use std::path::Path;
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Marks {
    pub bold: bool,
    pub italic: bool,
}

impl Marks {
    fn of(byte: u8) -> Marks {
        Marks {
            bold: matches!(byte, b'b' | b'x'),
            italic: matches!(byte, b'i' | b'x'),
        }
    }

    fn word(self) -> &'static str {
        match (self.bold, self.italic) {
            (false, false) => "plain",
            (true, false) => "bold",
            (false, true) => "italic",
            (true, true) => "both",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    Bold,
    Italic,
}

impl Mark {
    pub fn is_on(self, marks: Marks) -> bool {
        match self {
            Mark::Bold => marks.bold,
            Mark::Italic => marks.italic,
        }
    }

    fn word(self) -> &'static str {
        match self {
            Mark::Bold => "bold",
            Mark::Italic => "italic",
        }
    }
}

pub struct Editor {
    core: Result<Core, String>,
    /// The core's last answer to `show`: the text, and the marks of each character.
    text: String,
    marks: Rc<RefCell<Vec<Marks>>>,
    /// The marks for what is typed next, as long as the cursor is at this place.
    typing: Option<(usize, Marks)>,
    /// How many edits the core could undo, and how many that was when the file was last the same.
    depth: usize,
    saved_at: Option<usize>,
}

impl Editor {
    pub fn new(path: &Path) -> Editor {
        let mut editor = Editor {
            core: Core::start(path),
            text: String::new(),
            marks: Rc::default(),
            typing: None,
            depth: 0,
            saved_at: Some(0),
        };
        editor.show();
        editor
    }

    /// Why nothing works any more, if the core is gone.
    pub fn failure(&self) -> Option<&str> {
        self.core.as_ref().err().map(String::as_str)
    }

    pub fn marks(&self) -> Rc<RefCell<Vec<Marks>>> {
        self.marks.clone()
    }

    pub fn len(&self) -> usize {
        self.marks.borrow().len()
    }

    pub fn is_saved(&self) -> bool {
        self.saved_at == Some(self.depth)
    }

    /// Gives the reply. If the core is gone, that is remembered, and there is no reply.
    fn ask(&mut self, line: &[u8]) -> Option<String> {
        let reply = self.core.as_mut().ok()?.ask(line);
        match reply {
            Ok(reply) => Some(reply),
            Err(error) => {
                self.core = Err(error);
                None
            }
        }
    }

    fn show(&mut self) {
        let Some(reply) = self.ask(b"show") else { return };
        let parts = reply
            .strip_prefix("document ")
            .and_then(|rest| rest.split_once(' '));
        let Some((marks, text)) = parts else {
            self.core = Err("The core gave an answer that this window does not know".to_owned());
            return;
        };
        self.text = core::many_lines(text);
        *self.marks.borrow_mut() = marks.bytes().map(Marks::of).collect();
    }

    /// Sends a command, and then shows the document as it now is. Returns whether the command was done.
    fn change(&mut self, line: &[u8]) -> bool {
        let is_done = self.ask(line).is_some_and(|reply| reply == "ok");
        if is_done {
            self.show();
        }
        is_done
    }

    fn edit(&mut self, line: &[u8]) -> bool {
        let is_done = self.change(line);
        if is_done {
            // What was undone can't come back, and neither can the saved document if it was there.
            if self.saved_at.is_some_and(|saved| saved > self.depth) {
                self.saved_at = None;
            }
            self.depth += 1;
        }
        is_done
    }

    // ---- Marks

    /// What a letter typed at this place gets: the marks of the one before it, unless a button said otherwise.
    pub fn marks_at(&self, cursor: usize) -> Marks {
        match self.typing {
            Some((place, marks)) if place == cursor => marks,
            _ => cursor
                .checked_sub(1)
                .and_then(|before| self.marks.borrow().get(before).copied())
                .unwrap_or_default(),
        }
    }

    /// Whether the buttons show the mark as on: for a selection, if all of it has the mark.
    pub fn has(&self, mark: Mark, selection: &Range<usize>) -> bool {
        if selection.is_empty() {
            return mark.is_on(self.marks_at(selection.start));
        }
        let marks = self.marks.borrow();
        marks
            .get(selection.clone())
            .is_some_and(|marks| marks.iter().all(|&marks| mark.is_on(marks)))
    }

    /// Switches a mark for the selection. If nothing is selected, it is for what is typed next.
    pub fn switch(&mut self, mark: Mark, selection: &Range<usize>) {
        let on = !self.has(mark, selection);
        if selection.is_empty() {
            let mut marks = self.marks_at(selection.start);
            match mark {
                Mark::Bold => marks.bold = on,
                Mark::Italic => marks.italic = on,
            }
            self.typing = Some((selection.start, marks));
        } else {
            let on = if on { "on" } else { "off" };
            let Range { start, end } = selection;
            self.edit(format!("set {} {on} {start} {end}", mark.word()).as_bytes());
        }
    }

    /// The cursor is here now. A choice of marks for another place is over.
    pub fn cursor_is_at(&mut self, cursor: usize) {
        if self.typing.is_some_and(|(place, _)| place != cursor) {
            self.typing = None;
        }
    }

    // ---- Undo and redo. Each gives the place of the change, for the cursor.

    pub fn undo(&mut self) -> Option<usize> {
        let place = self.step(b"undo")?;
        self.depth = self.depth.saturating_sub(1);
        Some(place)
    }

    pub fn redo(&mut self) -> Option<usize> {
        let place = self.step(b"redo")?;
        self.depth += 1;
        Some(place)
    }

    fn step(&mut self, command: &[u8]) -> Option<usize> {
        let letters = |editor: &Editor| -> Vec<(char, Marks)> {
            let marks = editor.marks.borrow();
            editor.text.chars().zip(marks.iter().copied()).collect()
        };
        let before = letters(self);
        if !self.change(command) {
            return None;
        }
        self.typing = None;
        let after = letters(self);
        let short = before.len().min(after.len());
        let start = (0..short).take_while(|&i| before[i] == after[i]).count();
        let end = (0..short - start)
            .take_while(|&i| before[before.len() - 1 - i] == after[after.len() - 1 - i])
            .count();
        Some(after.len() - end)
    }

    // ---- Files. The core reads and writes them.

    pub fn open(&mut self, path: &Path) -> Result<(), String> {
        self.file("open", path)?;
        self.show();
        self.typing = None;
        self.depth = 0;
        self.saved_at = Some(0);
        Ok(())
    }

    pub fn save(&mut self, path: &Path) -> Result<(), String> {
        // The core puts a new file in the old one's place. If the path is a link, that has to happen where the
        // link leads, or the link itself would be replaced.
        let place = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
        self.file("save", &place)?;
        self.saved_at = Some(self.depth);
        Ok(())
    }

    fn file(&mut self, command: &str, path: &Path) -> Result<(), String> {
        match self.ask(&core::with_path(command, path)) {
            Some(reply) if reply == "ok" => Ok(()),
            Some(reply) => Err(core::explain(&reply)),
            None => Err(self.failure().unwrap_or("the core is gone").to_owned()),
        }
    }
}

/// The text area reads and changes the document through this.
impl TextBuffer for Editor {
    fn is_mutable(&self) -> bool {
        self.core.is_ok()
    }

    fn as_str(&self) -> &str {
        &self.text
    }

    fn insert_text(&mut self, text: &str, at: CharIndex) -> usize {
        // Windows ends its lines with two characters. Pasted text gets one.
        let text = text.replace("\r\n", "\n");
        let count = text.chars().count();
        let marks = self.marks_at(at.0);
        let mut line = format!("insert {} {} ", marks.word(), at.0).into_bytes();
        line.extend(core::one_line(text.as_bytes()));
        if count == 0 || !self.edit(&line) {
            return 0;
        }
        self.typing = Some((at.0 + count, marks));
        count
    }

    fn delete_char_range(&mut self, range: Range<CharIndex>) {
        let (start, end) = (range.start.0, range.end.0);
        // What replaces a selection looks like the selection's first letter.
        let marks = self.marks.borrow().get(start).copied();
        if start < end && self.edit(format!("delete {start} {end}").as_bytes()) {
            self.typing = marks.map(|marks| (start, marks));
        }
    }

    fn type_id(&self) -> TypeId {
        TypeId::of::<Self>()
    }
}
