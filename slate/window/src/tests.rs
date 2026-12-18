// Copyright 2026 Herath M W I Herath. SPDX-License-Identifier: AGPL-3.0-or-later

//! These drive the window as a person would, with the real core behind it.

use super::*;
use egui_kittest::{Harness, kittest::Queryable};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The proved core, which `build.sh` puts there.
fn real_core() -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../bin/slate-core"))
}

/// A new folder for one test.
fn folder() -> PathBuf {
    static COUNT: AtomicUsize = AtomicUsize::new(0);
    let number = COUNT.fetch_add(1, Ordering::Relaxed);
    let name = format!("slate-test-{}-{number}", std::process::id());
    let folder = std::env::temp_dir().join(name);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

/// Answers the file dialogs, in order. `None` is a press on Cancel.
type Answers = Arc<Mutex<Vec<(Ask, Option<PathBuf>)>>>;

struct Test {
    window: Harness<'static, Window>,
    answers: Answers,
}

impl Test {
    fn with(core: PathBuf, file: Option<PathBuf>) -> Test {
        let answers = Answers::default();
        let queue = answers.clone();
        let picker: Picker = Arc::new(move |ask, _| {
            let (expected, path) = queue.lock().unwrap().remove(0);
            assert_eq!(ask, expected);
            path
        });
        let window = Harness::builder()
            .with_size([820.0, 500.0])
            .with_max_steps(12)
            .allow_missing_glyphs()
            .build_eframe(move |creation| Window::new(&creation.egui_ctx, &core, file, picker));
        let mut test = Test { window, answers };
        test.window.run();
        test
    }

    fn new() -> Test {
        Test::with(real_core(), None)
    }

    fn answer(&self, ask: Ask, path: Option<&Path>) {
        let path = path.map(Path::to_owned);
        self.answers.lock().unwrap().push((ask, path));
    }

    fn wait_for_dialog(&mut self) {
        for _ in 0..500 {
            self.window.run();
            if self.window.state().asking.is_none() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("no answer from the dialog");
    }

    fn type_text(&mut self, text: &str) {
        for (index, part) in text.split('\n').enumerate() {
            if index > 0 {
                self.window.key_press(Key::Enter);
            }
            for letter in part.chars() {
                self.window.event(Event::Text(letter.into()));
            }
        }
        self.window.run();
    }

    fn keys(&mut self, modifiers: Modifiers, key: Key, times: usize) {
        for _ in 0..times {
            self.window.key_press_modifiers(modifiers, key);
            self.window.run();
        }
    }

    fn control(&mut self, key: Key) {
        self.keys(Modifiers::COMMAND, key, 1);
    }

    fn click(&mut self, label: &str) {
        self.window
            .get_by_role_and_label(egui::accesskit::Role::Button, label)
            .click();
        self.window.run();
    }

    /// The text as the window shows it, in the core's Markdown.
    fn shown(&self) -> String {
        let editor = &self.window.state().editor;
        let marks = editor.marks();
        let marks = marks.borrow();
        assert_eq!(marks.len(), editor.as_str().chars().count());
        let mut text = String::new();
        let mut now = Marks::default();
        let ends = std::iter::once(('\0', Marks::default()));
        for (letter, next) in editor.as_str().chars().zip(marks.iter().copied()).chain(ends) {
            text += if now.bold != next.bold { "**" } else { "" };
            text += if now.italic != next.italic { "*" } else { "" };
            text.push(letter);
            now = next;
        }
        text.pop();
        text
    }

    fn notice(&self) -> String {
        let notice = self.window.state().notice.clone();
        notice.map(|(text, _)| text).unwrap_or_default()
    }

    /// Saves a picture if `EDITOR_PICTURES` names a folder.
    fn picture(&mut self, name: &str) {
        if let Some(folder) = std::env::var_os("EDITOR_PICTURES") {
            let image = self.window.render().unwrap();
            let path = PathBuf::from(folder).join(format!("{name}.png"));
            image.save(path).unwrap();
        }
    }
}

#[test]
fn typing_and_marks_by_keyboard() {
    let mut test = Test::new();
    test.type_text("one ");
    test.control(Key::B);
    test.type_text("two");
    test.control(Key::I);
    test.type_text(" three");
    test.control(Key::B);
    test.control(Key::I);
    test.type_text("\nfour");
    assert_eq!(test.shown(), "one **two* three***\nfour");
    test.keys(Modifiers::NONE, Key::Backspace, 2);
    assert_eq!(test.shown(), "one **two* three***\nfo");
    test.picture("typing");
}

#[test]
fn marks_on_a_selection() {
    let mut test = Test::new();
    test.type_text("some words");
    test.keys(Modifiers::SHIFT, Key::ArrowLeft, 5);
    test.click("Bold");
    assert_eq!(test.shown(), "some **words**");
    test.click("Italic");
    assert_eq!(test.shown(), "some ***words***");
    test.control(Key::B);
    assert_eq!(test.shown(), "some *words*");
    // Only part of the whole text is italic, so the button first makes all of it so.
    test.control(Key::A);
    test.control(Key::I);
    assert_eq!(test.shown(), "*some words*");
    test.control(Key::I);
    assert_eq!(test.shown(), "some words");
    // What replaces a selection looks like it.
    test.control(Key::B);
    test.type_text("x");
    assert_eq!(test.shown(), "**x**");
}

/// A real click lasts for several frames, and egui drops a selection as soon as the button is held down.
#[test]
fn a_slow_click_keeps_the_selection() {
    let mut test = Test::new();
    test.type_text("some words");
    test.keys(Modifiers::SHIFT, Key::ArrowLeft, 5);
    for label in ["Bold", "Italic"] {
        let role = egui::accesskit::Role::Button;
        let pos = test.window.get_by_role_and_label(role, label).rect().center();
        test.window.hover_at(pos);
        test.window.run();
        for pressed in [true, false] {
            let modifiers = Modifiers::NONE;
            let button = egui::PointerButton::Primary;
            test.window.event(Event::PointerButton { pos, button, pressed, modifiers });
            // Each step is a quarter of a second, and a click may last for 0.8 seconds.
            for _ in 0..3 {
                test.window.step();
            }
        }
    }
    assert_eq!(test.shown(), "some ***words***");
    test.picture("selection");
    // The keyboard is back in the text, and what is typed replaces the selection.
    test.type_text("x");
    assert_eq!(test.shown(), "some ***x***");
}

/// On a slow computer, several keys can arrive in one frame. They still count in their order.
#[test]
fn keys_of_one_frame_stay_in_order() {
    let mut test = Test::new();
    let press = |test: &mut Test, letters: &str, key: Key| {
        test.window.event(Event::Text(letters.into()));
        test.window.key_press_modifiers(Modifiers::COMMAND, key);
    };
    press(&mut test, "a", Key::B);
    press(&mut test, "b", Key::I);
    press(&mut test, "c", Key::Z);
    press(&mut test, "d", Key::Y);
    test.window.run();
    // "c" was undone. The "d" after it ended the redo list.
    assert_eq!(test.shown(), "a**bd**");
}

#[test]
fn undo_and_redo_go_all_the_way() {
    let mut test = Test::new();
    test.type_text("ab");
    test.control(Key::A);
    test.control(Key::B);
    test.window.event(Event::Paste("new\r\ntext".into()));
    test.window.run();
    let steps = ["", "a", "ab", "**ab**", "", "**new\ntext**"];
    assert_eq!(test.shown(), steps[5]);
    for step in steps[..5].iter().rev() {
        test.control(Key::Z);
        assert_eq!(test.shown(), *step);
    }
    // There is nothing more to undo.
    test.control(Key::Z);
    assert_eq!(test.shown(), "");
    for step in &steps[1..4] {
        test.control(Key::Y);
        assert_eq!(test.shown(), *step);
    }
    test.click("Undo");
    assert_eq!(test.shown(), steps[2]);
    test.click("Redo");
    test.keys(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z, 1);
    test.click("Redo");
    assert_eq!(test.shown(), steps[5]);
    // A new edit ends the redo list.
    test.control(Key::Z);
    test.type_text("z");
    test.control(Key::Y);
    assert_eq!(test.shown(), "z");
}

#[test]
fn undo_goes_where_the_change_is() {
    let mut test = Test::new();
    test.type_text("abc");
    test.keys(Modifiers::NONE, Key::ArrowLeft, 2);
    test.type_text("X");
    test.keys(Modifiers::NONE, Key::ArrowRight, 2);
    test.control(Key::Z);
    test.type_text("Y");
    assert_eq!(test.shown(), "aYbc");
}

#[test]
fn a_choice_of_marks_ends_when_the_cursor_moves() {
    let mut test = Test::new();
    test.type_text("ab");
    test.control(Key::B);
    test.keys(Modifiers::NONE, Key::ArrowLeft, 1);
    test.keys(Modifiers::NONE, Key::ArrowRight, 1);
    test.type_text("c");
    assert_eq!(test.shown(), "abc");
}

#[test]
fn save_open_and_the_question() {
    let folder = folder();
    let file = folder.join("a \\ name.md");
    let mut test = Test::new();
    assert_eq!(test.window.state().title, "Untitled - Slate");
    test.control(Key::B);
    test.type_text("5 * 3 \\ 2");
    assert_eq!(test.window.state().title, "*Untitled - Slate");

    test.answer(Ask::Save, None);
    test.control(Key::S);
    test.wait_for_dialog();
    assert!(!test.window.state().editor.is_saved());
    test.answer(Ask::Save, Some(&file));
    test.control(Key::S);
    test.wait_for_dialog();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "**5 \\* 3 \\\\ 2**");
    assert_eq!(test.window.state().title, "a \\ name.md - Slate");

    // Saving again asks nothing. Undoing back to what was saved counts as saved.
    test.type_text("!");
    test.click("Save");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "**5 \\* 3 \\\\ 2!**");
    test.type_text("?");
    assert!(!test.window.state().editor.is_saved());
    test.control(Key::Z);
    assert!(test.window.state().editor.is_saved());
    test.type_text("?");

    let other = folder.join("other.md");
    std::fs::write(&other, "plain *it*\n").unwrap();
    test.click("Open");
    test.picture("question");
    test.click("Cancel");
    assert_eq!(test.shown(), "**5 * 3 \\ 2!?**");
    test.click("Open");
    test.answer(Ask::Open, Some(&other));
    test.click("Save first");
    test.wait_for_dialog();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "**5 \\* 3 \\\\ 2!?**");
    assert_eq!(test.shown(), "plain *it*\n");
    assert_eq!(test.notice(), "Opened other.md");
    test.control(Key::Z);
    assert_eq!(test.shown(), "plain *it*\n");

    let third = folder.join("third.md");
    test.type_text("x");
    test.answer(Ask::Save, Some(&third));
    test.click("Save as");
    test.wait_for_dialog();
    assert_eq!(std::fs::read_to_string(&third).unwrap(), "xplain *it*\n");
    assert_eq!(std::fs::read_to_string(&other).unwrap(), "plain *it*\n");
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn file_errors_are_shown_and_change_nothing() {
    let folder = folder();
    let bad = folder.join("bad.md");
    let mut test = Test::with(real_core(), Some(folder.join("missing.md")));
    assert_eq!(test.notice(), "Could not open missing.md: No such file or directory");
    for (content, why) in [
        (&b"a \xff b"[..], "the file is not text in UTF-8"),
        (b"a **** b", "the file has more than three stars in a row"),
        (b"a *b", "the file has a bold or italic that never ends"),
    ] {
        std::fs::write(&bad, content).unwrap();
        test.answer(Ask::Open, Some(&bad));
        test.control(Key::O);
        test.wait_for_dialog();
        assert_eq!(test.notice(), format!("Could not open bad.md: {why}"));
        assert_eq!(test.window.state().path, None);
    }
    test.picture("error");
    test.type_text("kept");
    test.answer(Ask::Save, Some(&folder.join("no such folder/x.md")));
    test.control(Key::S);
    test.wait_for_dialog();
    assert_eq!(test.notice(), "Could not save x.md: No such file or directory");
    assert!(!test.window.state().editor.is_saved());
    assert_eq!(test.shown(), "kept");
    std::fs::remove_dir_all(folder).unwrap();
}

/// Saving puts a new file in the old one's place. It keeps the old one's rights, and goes where a link leads.
#[test]
fn saving_respects_the_old_file() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let folder = folder();
    let rights = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
    let set = |path: &Path, mode| {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    let (private, link, fixed) = (folder.join("private.md"), folder.join("link.md"), folder.join("fixed.md"));
    std::fs::write(&private, "old").unwrap();
    set(&private, 0o600);
    symlink(&private, &link).unwrap();
    let mut test = Test::with(real_core(), Some(link.clone()));
    test.type_text("new ");
    test.click("Save");
    assert_eq!(test.notice(), "Saved link.md");
    assert_eq!(std::fs::read_to_string(&private).unwrap(), "new old");
    assert_eq!(rights(&private), 0o600);
    assert!(std::fs::symlink_metadata(&link).unwrap().is_symlink());

    // A file that may not be written stays as it is, and the person hears why.
    std::fs::write(&fixed, "fixed").unwrap();
    set(&fixed, 0o444);
    test.type_text("x");
    test.answer(Ask::Save, Some(&fixed));
    test.click("Save as");
    test.wait_for_dialog();
    assert_eq!(test.notice(), "Could not save fixed.md: the old file is read-only, or not an ordinary file");
    assert!(!test.window.state().editor.is_saved());
    assert_eq!(std::fs::read_to_string(&fixed).unwrap(), "fixed");
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 3);
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn closing_asks_about_unsaved_changes() {
    let close = |test: &mut Test| {
        let root = egui::ViewportId::ROOT;
        let viewport = test.window.input_mut().viewports.entry(root).or_default();
        viewport.events.push(egui::ViewportEvent::Close);
        test.window.run();
        let viewport = test.window.input_mut().viewports.entry(root).or_default();
        viewport.events.clear();
        test.window.run();
    };
    let mut test = Test::new();
    close(&mut test);
    assert_eq!(test.window.state().question, None);
    test.type_text("x");
    close(&mut test);
    assert_eq!(test.window.state().question, Some(Next::Close));
    test.click("Cancel");
    assert!(!test.window.state().may_close);
    close(&mut test);
    test.click("Close without saving");
    assert!(test.window.state().may_close);
}

#[test]
fn letters_of_all_kinds() {
    let mut test = Test::new();
    // As eframe does for the real window.
    let provider = egui_system_font_provider::SystemFontProvider::new();
    test.window.ctx.add_font_provider(Arc::new(provider));
    test.type_text("naïve 文字 😀 **");
    test.keys(Modifiers::SHIFT, Key::ArrowLeft, 2);
    test.control(Key::B);
    assert_eq!(test.shown(), "naïve 文字 😀 ******");
    test.picture("letters");
    test.keys(Modifiers::NONE, Key::ArrowLeft, 1);
    test.keys(Modifiers::NONE, Key::Backspace, 2);
    assert_eq!(test.shown(), "naïve 文字 ******");
    // An input method first shows half a letter, and then gives the whole one. Undo sees only the whole one.
    let preedit = ImeEvent::Preedit { text: "´".into(), active_range_chars: None };
    test.window.event(Event::Ime(preedit));
    test.window.run();
    assert_eq!(test.window.state().composing, "´");
    assert_eq!(test.shown(), "naïve 文字 ******");
    test.window.event(Event::Ime(ImeEvent::Commit("é".into())));
    test.window.run();
    assert_eq!(test.window.state().composing, "");
    assert_eq!(test.shown(), "naïve 文字 é******");
    test.control(Key::Z);
    assert_eq!(test.shown(), "naïve 文字 ******");
}

#[test]
fn a_long_document_scrolls_with_the_cursor() {
    let mut test = Test::new();
    let text: String = (1..=200).map(|line| format!("line {line}\n")).collect();
    test.window.event(Event::Paste(text.clone()));
    test.window.run();
    assert_eq!(test.shown(), text);
    test.picture("long-end");
    test.control(Key::Z);
    assert_eq!(test.shown(), "");
    test.control(Key::Y);
    assert_eq!(test.shown(), text);
    test.picture("long-redone");
}

#[test]
fn a_missing_core_is_reported() {
    let mut test = Test::with(PathBuf::from("/nowhere/slate-core"), None);
    test.type_text("x");
    assert_eq!(test.shown(), "");
    let failure = test.window.state().editor.failure().unwrap().to_owned();
    assert!(failure.starts_with("The core did not start: /nowhere/slate-core"));
    test.picture("no-core");
}
