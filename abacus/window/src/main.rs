// Copyright 2026 Herath M W I Herath. SPDX-License-Identifier: AGPL-3.0-or-later

//! Abacus: a calculator window. It does no arithmetic: a separate, proved program does, one line at a time.

mod engine;
mod line;

use eframe::egui::{
    self, Button, Color32, Event, Key, Label, RichText, ScrollArea, TextStyle, TextWrapMode, Ui,
    UiBuilder, WidgetText, vec2,
};
use line::Line;
use std::path::PathBuf;

const KEYS: [[&str; 4]; 5] = [
    ["C", "Back", "(", ")"],
    ["7", "8", "9", "÷"],
    ["4", "5", "6", "×"],
    ["1", "2", "3", "-"],
    ["0", "rem", "=", "+"],
];
const GAP: f32 = 8.0;
const ABOVE_HEIGHT: f32 = 32.0;
const MAIN_HEIGHT: f32 = 60.0;

struct Calculator {
    engine: PathBuf,
    line: Line,
}

impl Calculator {
    fn new(engine: PathBuf) -> Self {
        Calculator {
            engine,
            line: Line::default(),
        }
    }

    fn equals(&mut self) {
        // A second `=` has nothing new to ask, and neither does an empty line.
        if self.line.reply().is_none() && !self.line.text().is_empty() {
            let reply = engine::ask(&self.engine, &self.line.to_send());
            self.line.show(reply);
        }
    }

    fn press(&mut self, key: &str) {
        match key {
            "=" => self.equals(),
            "C" => self.line.clear(),
            "Back" => self.line.backspace(),
            "+" | "-" | "×" | "÷" | "rem" => self.line.operator(key),
            _ => self.line.push(key),
        }
    }

    fn type_text(&mut self, text: &str) {
        for (index, part) in text.split('=').enumerate() {
            if index > 0 {
                self.equals();
            }
            self.line.type_text(part);
        }
    }

    fn read_keyboard(&mut self, ui: &Ui) {
        // Someone who moves between buttons with Tab presses them with Enter or Space.
        let on_a_button = ui.memory(|memory| memory.focused().is_some());
        for event in ui.input(|input| input.events.clone()) {
            match event {
                Event::Text(text) if !(on_a_button && text == " ") => self.type_text(&text),
                Event::Paste(text) => self.line.type_text(&text),
                Event::Key {
                    key, pressed: true, ..
                } => match key {
                    Key::Enter if !on_a_button => self.equals(),
                    Key::Backspace => self.line.backspace(),
                    Key::Escape | Key::Delete => self.line.clear(),
                    _ => {}
                },
                _ => {}
            }
        }
    }

    fn show_display(&self, ui: &mut Ui) {
        let (above, main, is_error) = match self.line.reply() {
            Some(reply) => (
                format!("{} =", reply.asked),
                reply.text.as_str(),
                !reply.is_number,
            ),
            None if self.line.text().is_empty() => (String::new(), "0", false),
            None => (String::new(), self.line.text(), false),
        };
        let mut main = RichText::new(main)
            .size(if is_error { 24.0 } else { 34.0 })
            .strong();
        if is_error {
            let dark = ui.visuals().dark_mode;
            main = main.color(if dark {
                Color32::from_rgb(255, 160, 140)
            } else {
                Color32::from_rgb(165, 30, 20)
            });
        }
        egui::Frame::group(ui.style())
            .fill(ui.visuals().extreme_bg_color)
            .show(ui, |ui| {
                // The heights are fixed, so that the buttons never move.
                let width = ui.available_width();
                let above = RichText::new(above).size(18.0);
                for (name, height, text) in
                    [("above", ABOVE_HEIGHT, above), ("main", MAIN_HEIGHT, main)]
                {
                    let (_, space) = ui.allocate_space(vec2(width, height));
                    ui.scope_builder(UiBuilder::new().max_rect(space), |ui| {
                        // Text that fits stands on the right. Longer text shows its end, and scrolls.
                        let text = WidgetText::from(text).into_galley(
                            ui,
                            Some(TextWrapMode::Extend),
                            f32::INFINITY,
                            TextStyle::Body,
                        );
                        let gap = (width - text.size().x).max(0.0);
                        ScrollArea::horizontal()
                            .id_salt(name)
                            .stick_to_right(true)
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing.x = 0.0;
                                ui.horizontal(|ui| {
                                    ui.add_space(gap);
                                    ui.add(Label::new(text));
                                });
                            });
                    });
                }
            });
    }

    fn show_keys(&mut self, ui: &mut Ui) {
        ui.spacing_mut().item_spacing = vec2(GAP, GAP);
        let size = vec2(
            (ui.available_width() - 3.0 * GAP) / 4.0,
            (ui.available_height() - 4.0 * GAP) / 5.0,
        );
        for row in KEYS {
            ui.horizontal(|ui| {
                for key in row {
                    let mut text = RichText::new(key).size(26.0);
                    let mut button = Button::new(text.clone());
                    if key == "=" {
                        text = text.color(Color32::WHITE).strong();
                        button = Button::new(text).fill(Color32::from_rgb(30, 95, 175));
                    }
                    if ui.add_sized(size, button).clicked() {
                        self.press(key);
                    }
                }
            });
        }
    }
}

impl eframe::App for Calculator {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.read_keyboard(ui);
        egui::CentralPanel::default().show(ui, |ui| {
            self.show_display(ui);
            ui.add_space(GAP);
            self.show_keys(ui);
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Abacus")
            .with_app_id("abacus")
            .with_inner_size([360.0, 520.0])
            .with_min_inner_size([280.0, 400.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Abacus",
        options,
        Box::new(|_| Ok(Box::new(Calculator::new(engine::path())))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{Harness, kittest::Queryable};

    /// The real engine, which `build.sh` puts there.
    fn proved_engine() -> PathBuf {
        PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../bin/abacus-engine"))
    }

    fn window(engine: PathBuf) -> Harness<'static, Calculator> {
        Harness::builder()
            .with_size([360.0, 520.0])
            .build_eframe(|_| Calculator::new(engine))
    }

    fn reply(window: &Harness<Calculator>) -> String {
        window
            .state()
            .line
            .reply()
            .map(|reply| reply.text.clone())
            .unwrap_or_default()
    }

    /// Saves a picture if `CALCULATOR_PICTURES` names a folder.
    fn picture(window: &mut Harness<Calculator>, name: &str) {
        if let Some(folder) = std::env::var_os("CALCULATOR_PICTURES") {
            let image = window.render().unwrap();
            image
                .save(PathBuf::from(folder).join(format!("{name}.png")))
                .unwrap();
        }
    }

    #[test]
    fn every_button_works() {
        let mut window = window(proved_engine());
        let mut click = |keys: &[&str]| {
            for key in keys {
                window
                    .get_by_role_and_label(egui::accesskit::Role::Button, key)
                    .click();
                window.run();
            }
            (window.state().line.text().to_owned(), reply(&window))
        };
        assert_eq!(
            click(&["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"]).0,
            "1234567890"
        );
        assert_eq!(click(&["Back", "Back"]).0, "12345678");
        assert_eq!(click(&["C"]).0, "");
        assert_eq!(click(&["(", "2", "+", "3", ")", "×", "4", "="]).1, "20");
        assert_eq!(click(&["÷", "3", "="]).1, "6");
        assert_eq!(click(&["C", "-", "7", "rem", "4", "="]).1, "-3");
        assert_eq!(click(&["C", "9", "-", "1", "0", "="]).1, "-1");
        picture(&mut window, "number");
    }

    #[test]
    fn the_keyboard_works() {
        let mut window = window(proved_engine());
        for text in ["2", "+", "3", "*", "4"] {
            window.event(Event::Text(text.into()));
        }
        window.run();
        picture(&mut window, "typing");
        window.key_press(Key::Enter);
        window.run();
        assert_eq!(reply(&window), "14");
        window.key_press(Key::Escape);
        window.event(Event::Text("7/05".into()));
        window.key_press(Key::Backspace);
        window.event(Event::Text("=".into()));
        window.run();
        assert_eq!(reply(&window), "Error: divide by zero");
        picture(&mut window, "error");
        window.key_press(Key::Escape);
        window.event(Event::Paste("9223372036854775807 + 1\n".into()));
        window.key_press(Key::Enter);
        window.run();
        assert_eq!(reply(&window), "Error: too large");
        window.event(Event::Text("2 + + 3 =".into()));
        window.run();
        assert_eq!(reply(&window), "Error: cannot read");
    }

    #[test]
    fn the_buttons_stay_put() {
        let mut window = window(proved_engine());
        let place = |window: &Harness<Calculator>| {
            window
                .get_by_role_and_label(egui::accesskit::Role::Button, "=")
                .rect()
        };
        window.run();
        let before = place(&window);
        window.event(Event::Text(format!("{}1", "1+".repeat(60))));
        window.run();
        picture(&mut window, "long-typing");
        // The end of the line is in view.
        let end = window.get_by_label_contains("1 + 1").rect().right();
        assert!((330.0..=352.0).contains(&end), "{end}");
        window.key_press(Key::Enter);
        window.run();
        assert_eq!(reply(&window), "61");
        assert_eq!(place(&window), before);
        picture(&mut window, "long");
        window.event(Event::Text("1/0=".into()));
        window.run();
        assert_eq!(place(&window), before);
    }

    #[test]
    fn a_missing_engine_is_reported() {
        let mut window = window(PathBuf::from("/nowhere/engine"));
        window.event(Event::Text("1=".into()));
        window.run();
        assert!(reply(&window).starts_with("The engine did not start"));
    }
}
