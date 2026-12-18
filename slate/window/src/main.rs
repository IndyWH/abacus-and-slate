// Copyright 2026 Herath M W I Herath. SPDX-License-Identifier: AGPL-3.0-or-later

//! Slate: a small word processor. A separate, proved program holds the document: this window shows what that one says,
//! and sends it every change.

mod core;
mod editor;

use editor::{Editor, Mark, Marks};
use eframe::egui::{
    self, Button, Color32, CursorIcon, Event, FontData, FontDefinitions, FontFamily, FontId, Id,
    ImeEvent, Key, KeyboardShortcut, Modifiers, RichText, ScrollArea, TextBuffer, TextEdit,
    TextFormat, Ui, ViewportCommand,
    text::{CCursor, CCursorRange, LayoutJob},
};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::sync::{Arc, OnceLock};

const TEXT_SIZE: f32 = 18.0;

const BOLD: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::B);
const ITALIC: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::I);
const UNDO: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Z);
const REDO: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Y);
const REDO_TOO: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::Z);
const OPEN: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::O);
const SAVE: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::S);
const SAVE_AS: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::S);

/// What to ask the person a file for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Ask {
    Open,
    Save,
}

/// Asks for a file, and waits for the answer. Tests put their own in its place.
type Picker = Arc<dyn Fn(Ask, Option<PathBuf>) -> Option<PathBuf> + Send + Sync>;

fn ask_the_desktop(ask: Ask, now: Option<PathBuf>) -> Option<PathBuf> {
    let mut dialog = rfd::FileDialog::new()
        .add_filter("Markdown", &["md", "markdown"])
        .add_filter("All files", &["*"]);
    if let Some(folder) = now.as_deref().and_then(Path::parent) {
        dialog = dialog.set_directory(folder);
    }
    match ask {
        Ask::Open => dialog.pick_file(),
        Ask::Save => {
            let name = now.as_deref().and_then(Path::file_name);
            let name = name.map_or("Untitled.md".into(), |name| name.to_string_lossy());
            dialog.set_file_name(name).save_file()
        }
    }
}

/// What waits until unsaved changes are dealt with.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Next {
    Open,
    Close,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Mark(Mark),
    Undo,
    Redo,
    Open,
    Save,
    SaveAs,
}

struct Window {
    editor: Editor,
    path: Option<PathBuf>,
    /// The last thing to tell about a file, and whether it went wrong.
    notice: Option<(String, bool)>,
    picker: Picker,
    /// A file dialog is open.
    asking: Option<(Ask, Receiver<Option<PathBuf>>)>,
    /// The question about unsaved changes is open.
    question: Option<Next>,
    /// To do once the document is saved.
    after_saving: Option<Next>,
    may_close: bool,
    /// Letters that a keyboard's input method is still putting together.
    composing: String,
    /// The cursor or the selection. The text area forgets its selection when a button is clicked.
    cursor: CCursorRange,
    /// The text area has to show the cursor's place.
    scroll: bool,
    /// The text area gets the keyboard and the selection back. That waits for the end of the frame, since a
    /// click on a button takes the keyboard away from it only then.
    focus: bool,
    /// What a key asks for, once the text area has had the events before it. Those after it wait a frame.
    pressed: Option<Action>,
    later: Vec<Event>,
    title: String,
}

impl Window {
    fn new(context: &egui::Context, core: &Path, file: Option<PathBuf>, picker: Picker) -> Window {
        context.set_fonts(fonts());
        let mut window = Window {
            editor: Editor::new(core),
            path: None,
            notice: None,
            picker,
            asking: None,
            question: None,
            after_saving: None,
            may_close: false,
            composing: String::new(),
            cursor: CCursorRange::default(),
            scroll: false,
            focus: true,
            pressed: None,
            later: Vec::new(),
            title: String::new(),
        };
        if let Some(file) = file {
            window.open(&file);
        }
        window
    }

    fn name(&self) -> String {
        name_of(self.path.as_deref())
    }

    // ---- Files

    fn open(&mut self, path: &Path) {
        match self.editor.open(path) {
            Ok(()) => {
                self.path = Some(path.to_owned());
                self.notice = Some((format!("Opened {}", self.name()), false));
            }
            Err(why) => {
                let name = name_of(Some(path));
                self.notice = Some((format!("Could not open {name}: {why}"), true));
            }
        }
    }

    fn save(&mut self, context: &egui::Context, path: &Path) {
        match self.editor.save(path) {
            Ok(()) => {
                self.path = Some(path.to_owned());
                self.notice = Some((format!("Saved {}", self.name()), false));
                if let Some(next) = self.after_saving.take() {
                    self.go_on(context, next);
                }
            }
            Err(why) => {
                self.after_saving = None;
                let name = name_of(Some(path));
                let text = match why.strip_prefix("the new file is in place, but ") {
                    Some(doubt) => format!("{name} has the new text, but {doubt}"),
                    None => format!("Could not save {name}: {why}"),
                };
                self.notice = Some((text, true));
            }
        }
    }

    /// The dialog has a thread of its own, so that the window keeps drawing.
    fn ask(&mut self, context: &egui::Context, ask: Ask) {
        let (answer, answers) = channel();
        let (picker, now, context) = (self.picker.clone(), self.path.clone(), context.clone());
        std::thread::spawn(move || {
            let _ = answer.send(picker(ask, now));
            context.request_repaint();
        });
        self.asking = Some((ask, answers));
    }

    fn hear_answer(&mut self, context: &egui::Context) {
        let Some((ask, answers)) = &self.asking else { return };
        let (ask, path) = match answers.try_recv() {
            Ok(path) => (*ask, path),
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => {
                self.notice = Some(("The file dialog could not be shown".to_owned(), true));
                (*ask, None)
            }
        };
        self.asking = None;
        match (ask, path) {
            (Ask::Open, Some(path)) => {
                self.open(&path);
                self.go_to(0);
            }
            (Ask::Save, Some(path)) => self.save(context, &path),
            (_, None) => self.after_saving = None,
        }
        self.focus = true;
    }

    fn go_on(&mut self, context: &egui::Context, next: Next) {
        match next {
            Next::Open => self.ask(context, Ask::Open),
            Next::Close => {
                self.may_close = true;
                context.send_viewport_cmd(ViewportCommand::Close);
            }
        }
    }

    fn unless_unsaved(&mut self, context: &egui::Context, next: Next) {
        if self.editor.is_saved() {
            self.go_on(context, next);
        } else {
            self.question = Some(next);
        }
    }

    // ---- Buttons and keys

    fn act(&mut self, context: &egui::Context, action: Action) {
        match action {
            Action::Mark(mark) => self.editor.switch(mark, &self.selection()),
            Action::Undo | Action::Redo => {
                let place = match action {
                    Action::Undo => self.editor.undo(),
                    _ => self.editor.redo(),
                };
                if let Some(place) = place {
                    self.go_to(place);
                }
            }
            Action::Open => self.unless_unsaved(context, Next::Open),
            Action::Save => match self.path.clone() {
                Some(path) => self.save(context, &path),
                None => self.ask(context, Ask::Save),
            },
            Action::SaveAs => self.ask(context, Ask::Save),
        }
        self.focus = true;
    }

    /// Takes the keys of the buttons before the text area sees them. It has an undo of its own, which must
    /// never run. Letters typed before such a key in the same frame still come first.
    fn read_keys(&mut self, context: &egui::Context) {
        // The longer ones come first, since Ctrl+S would also fit Ctrl+Shift+S.
        let keys = [
            (SAVE_AS, Action::SaveAs),
            (REDO_TOO, Action::Redo),
            (BOLD, Action::Mark(Mark::Bold)),
            (ITALIC, Action::Mark(Mark::Italic)),
            (UNDO, Action::Undo),
            (REDO, Action::Redo),
            (OPEN, Action::Open),
            (SAVE, Action::Save),
        ];
        let action_of = |event: &Event| match event {
            Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } => keys
                .iter()
                .find(|(known, _)| {
                    known.logical_key == *key && modifiers.matches_logically(known.modifiers)
                })
                .map(|&(_, action)| action),
            _ => None,
        };
        let mut events = std::mem::take(&mut self.later);
        context.input_mut(|input| events.append(&mut input.events));
        let first = events.iter().position(|event| action_of(event).is_some());
        if let Some(first) = first {
            self.later = events.split_off(first + 1);
            self.pressed = events.pop().as_ref().and_then(action_of);
        }
        context.input_mut(|input| input.events = events);
        // Half-made letters aren't part of the document, so only finished ones go to the text area.
        let composing = &mut self.composing;
        context.input_mut(|input| {
            input.events.retain(|event| match event {
                Event::Ime(ImeEvent::Preedit { text, .. }) => {
                    composing.clone_from(text);
                    false
                }
                Event::Ime(ImeEvent::Commit(_)) => {
                    composing.clear();
                    true
                }
                _ => true,
            });
        });
    }

    fn selection(&self) -> Range<usize> {
        let [start, end] = self.cursor.sorted_cursors();
        let len = self.editor.len();
        start.index.0.min(len)..end.index.0.min(len)
    }

    fn go_to(&mut self, place: usize) {
        self.cursor = CCursorRange::one(CCursor::new(place));
        self.scroll = true;
    }

    /// Nothing else has to be answered first.
    fn is_free(&self) -> bool {
        self.asking.is_none() && self.question.is_none() && self.editor.failure().is_none()
    }

    fn show_buttons(&mut self, ui: &mut Ui) {
        let selection = self.selection();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().button_padding = egui::vec2(10.0, 6.0);
            let buttons = [
                (RichText::new("Bold").font(font(true, false, 15.0)), Action::Mark(Mark::Bold), BOLD),
                (RichText::new("Italic").font(font(false, true, 15.0)), Action::Mark(Mark::Italic), ITALIC),
                (RichText::new("Undo").size(15.0), Action::Undo, UNDO),
                (RichText::new("Redo").size(15.0), Action::Redo, REDO),
                (RichText::new("Open").size(15.0), Action::Open, OPEN),
                (RichText::new("Save").size(15.0), Action::Save, SAVE),
                (RichText::new("Save as").size(15.0), Action::SaveAs, SAVE_AS),
            ];
            for (label, action, key) in buttons {
                if matches!(action, Action::Undo | Action::Open) {
                    ui.separator();
                }
                let is_on = match action {
                    Action::Mark(mark) => self.editor.has(mark, &selection),
                    _ => false,
                };
                let button = ui
                    .add_enabled(self.is_free(), Button::new(label).selected(is_on))
                    .on_hover_text(ui.ctx().format_shortcut(&key));
                if button.clicked() {
                    self.act(ui.ctx(), action);
                }
            }
        });
    }

    fn show_status(&self, ui: &mut Ui) {
        let count = self.editor.len();
        let count = format!("{count} character{}", if count == 1 { "" } else { "s" });
        // The count comes first, at the right, so that a long message wraps before it.
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(count);
                let rest = egui::Layout::left_to_right(egui::Align::Center).with_main_wrap(true);
                ui.with_layout(rest, |ui| self.show_message(ui));
            });
        });
    }

    fn show_message(&self, ui: &mut Ui) {
        if let Some(failure) = self.editor.failure() {
            let text = format!("{failure}. The text can't be changed or saved any more.");
            ui.label(RichText::new(text).color(red(ui)));
        } else if !self.composing.is_empty() {
            ui.label(format!("Typing: {}", self.composing));
        } else if let Some((text, is_error)) = &self.notice {
            let text = RichText::new(text);
            ui.label(if *is_error { text.color(red(ui)) } else { text });
        }
    }

    fn show_text(&mut self, ui: &mut Ui) {
        let marks = self.editor.marks();
        let color = ui.visuals().strong_text_color();
        let mut layouter = |ui: &Ui, text: &dyn TextBuffer, width: f32| {
            let mut job = styled(text.as_str(), &marks.borrow(), color);
            job.wrap.max_width = width;
            ui.fonts_mut(|fonts| fonts.layout_job(job))
        };
        let is_free = self.is_free();
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let space = ui.available_size();
            let area = TextEdit::multiline(&mut self.editor)
                .id(text_area())
                .font(font(false, false, TEXT_SIZE))
                .desired_width(f32::INFINITY)
                .min_size(space)
                .margin(egui::Margin::symmetric(16, 12))
                .lock_focus(true)
                .interactive(is_free)
                .layouter(&mut layouter);
            let output = area.show(ui);
            // For screen readers.
            ui.ctx()
                .accesskit_node_builder(text_area(), |node| node.set_label("Document"));
            let Some(mut state) = TextEdit::load_state(ui.ctx(), text_area()) else { return };
            if let Some(range) = state.cursor.char_range()
                && !self.focus
                && ui.memory(|memory| memory.has_focus(text_area()))
            {
                self.cursor = range;
                self.editor.cursor_is_at(range.primary.index.0);
                if std::mem::take(&mut self.scroll) {
                    let place = output.galley.pos_from_cursor(range.primary);
                    ui.scroll_to_rect(place.translate(output.galley_pos.to_vec2()), None);
                }
            }
            // The text area keeps old texts for an undo of its own. The core does that.
            state.clear_undoer();
            state.store(ui.ctx(), text_area());
        });
    }

    fn show_question(&mut self, ui: &mut Ui) {
        let Some(next) = self.question else { return };
        let mut answer = None;
        let modal = egui::Modal::new(Id::unique("unsaved")).show(ui.ctx(), |ui| {
            ui.set_max_width(380.0);
            ui.heading("Save your changes first?");
            ui.add_space(6.0);
            ui.label(format!("{} has changes that aren't saved.", self.name()));
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                let without = match next {
                    Next::Open => "Open without saving",
                    Next::Close => "Close without saving",
                };
                for (label, choice) in [("Save first", 0), (without, 1), ("Cancel", 2)] {
                    if ui.button(RichText::new(label).size(15.0)).clicked() {
                        answer = Some(choice);
                    }
                }
            });
        });
        if modal.should_close() {
            answer = Some(2);
        }
        let Some(answer) = answer else { return };
        self.question = None;
        match answer {
            0 => {
                self.after_saving = Some(next);
                self.act(ui.ctx(), Action::Save);
            }
            1 => self.go_on(ui.ctx(), next),
            _ => self.focus = true,
        }
    }

    fn set_title(&mut self, context: &egui::Context) {
        let star = if self.editor.is_saved() { "" } else { "*" };
        let title = format!("{star}{} - Slate", self.name());
        if title != self.title {
            context.send_viewport_cmd(ViewportCommand::Title(title.clone()));
            self.title = title;
        }
    }
}

impl eframe::App for Window {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let context = ui.ctx().clone();
        self.hear_answer(&context);
        // If the core is gone, saving can't help, so nothing holds the window open.
        let can_wait = !self.may_close && self.editor.failure().is_none();
        if context.input(|input| input.viewport().close_requested())
            && can_wait
            && !self.editor.is_saved()
        {
            context.send_viewport_cmd(ViewportCommand::CancelClose);
            if self.asking.is_none() {
                self.question = Some(Next::Close);
            }
        }
        self.read_keys(&context);
        egui::Panel::top("buttons").show(ui, |ui| {
            ui.add_space(4.0);
            self.show_buttons(ui);
            ui.add_space(4.0);
        });
        egui::Panel::bottom("status").show(ui, |ui| self.show_status(ui));
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(ui.visuals().text_edit_bg_color()))
            .show(ui, |ui| self.show_text(ui));
        self.show_question(ui);
        if let Some(action) = self.pressed.take()
            && self.is_free()
        {
            self.act(&context, action);
        }
        if self.focus && self.is_free() {
            self.focus = false;
            let mut state = TextEdit::load_state(&context, text_area()).unwrap_or_default();
            state.cursor.set_char_range(Some(self.cursor));
            state.store(&context, text_area());
            context.memory_mut(|memory| memory.request_focus(text_area()));
            context.request_repaint();
        }
        if !self.later.is_empty() {
            context.request_repaint();
        }
        if self.asking.is_some() {
            context.set_cursor_icon(CursorIcon::Wait);
        }
        self.set_title(&context);
    }
}

// ---- The text area

fn text_area() -> Id {
    Id::unique("the text")
}

/// The text with its marks, as runs of characters that look the same.
fn styled(text: &str, marks: &[Marks], color: Color32) -> LayoutJob {
    let mut job = LayoutJob::default();
    let mut start = 0;
    let mut now = marks.first().copied().unwrap_or_default();
    let format = |marks: Marks| TextFormat::simple(font(marks.bold, marks.italic, TEXT_SIZE), color);
    for ((at, _), &marks) in text.char_indices().zip(marks) {
        if marks != now {
            job.append(&text[start..at], 0.0, format(now));
            (start, now) = (at, marks);
        }
    }
    job.append(&text[start..], 0.0, format(now));
    job
}

// ---- Looks

fn font(bold: bool, italic: bool, size: f32) -> FontId {
    static FAMILIES: OnceLock<[FontFamily; 4]> = OnceLock::new();
    let families = FAMILIES.get_or_init(|| {
        ["regular", "italic", "bold", "both"].map(|name| FontFamily::Name(name.into()))
    });
    FontId::new(size, families[2 * usize::from(bold) + usize::from(italic)].clone())
}

/// Liberation Sans, which has real bold and italic letters. What it lacks comes from egui's own fonts, and then
/// from those of the system.
fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let others = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let files: [(&str, &[u8]); 4] = [
        ("regular", include_bytes!("../fonts/LiberationSans-Regular.ttf")),
        ("italic", include_bytes!("../fonts/LiberationSans-Italic.ttf")),
        ("bold", include_bytes!("../fonts/LiberationSans-Bold.ttf")),
        ("both", include_bytes!("../fonts/LiberationSans-BoldItalic.ttf")),
    ];
    for (name, bytes) in files {
        let file = format!("Liberation Sans {name}");
        fonts
            .font_data
            .insert(file.clone(), FontData::from_static(bytes).into());
        let family = std::iter::once(file).chain(others.clone()).collect();
        fonts.families.insert(FontFamily::Name(name.into()), family);
    }
    fonts
}

fn red(ui: &Ui) -> Color32 {
    if ui.visuals().dark_mode {
        Color32::from_rgb(255, 160, 140)
    } else {
        Color32::from_rgb(165, 30, 20)
    }
}

fn name_of(path: Option<&Path>) -> String {
    path.and_then(Path::file_name)
        .map_or("Untitled".to_owned(), |name| name.to_string_lossy().into_owned())
}

fn main() -> eframe::Result {
    // The core may stand in another folder than this one, so it gets the whole path.
    let file = std::env::args_os()
        .nth(1)
        .and_then(|file| std::path::absolute(file).ok());
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Slate")
            .with_app_id("slate")
            .with_inner_size([820.0, 640.0])
            .with_min_inner_size([420.0, 260.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Slate",
        options,
        Box::new(|creation| {
            let picker = Arc::new(ask_the_desktop);
            let window = Window::new(&creation.egui_ctx, &core::path(), file, picker);
            Ok(Box::new(window))
        }),
    )
}

#[cfg(test)]
mod tests;
