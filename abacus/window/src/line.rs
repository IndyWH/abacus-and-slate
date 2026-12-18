// Copyright 2026 Herath M W I Herath. SPDX-License-Identifier: AGPL-3.0-or-later

//! What the display holds, and what each key does to it.

/// What the last `=` gave.
#[derive(Clone, Debug, PartialEq)]
pub struct Reply {
    /// The line that was sent, as it was shown.
    pub asked: String,
    pub text: String,
    /// False if it is an error message.
    pub is_number: bool,
}

#[derive(Default)]
pub struct Line {
    text: String,
    reply: Option<Reply>,
}

const OPERATORS: [&str; 5] = ["+", "-", "×", "÷", "rem"];

impl Line {
    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn reply(&self) -> Option<&Reply> {
        self.reply.as_ref()
    }

    /// What the engine gets: the same line, with `*` and `/`.
    pub fn to_send(&self) -> String {
        self.text.replace('×', "*").replace('÷', "/")
    }

    pub fn show(&mut self, reply: Result<String, String>) {
        let (text, is_number) = match reply {
            Ok(text) => {
                let is_number = !text.starts_with("Error");
                (text, is_number)
            }
            Err(text) => (text, false),
        };
        self.reply = Some(Reply {
            asked: self.text.clone(),
            text,
            is_number,
        });
    }

    pub fn clear(&mut self) {
        *self = Line::default();
    }

    /// After a number, an operator goes on from it. Anything else starts a new line.
    fn go_on(&mut self, with_operator: bool) {
        if let Some(reply) = self.reply.take() {
            self.text = if with_operator && reply.is_number {
                reply.text
            } else {
                String::new()
            };
        }
    }

    pub fn push(&mut self, text: &str) {
        self.go_on(false);
        self.text.push_str(text);
    }

    pub fn operator(&mut self, operator: &str) {
        self.go_on(true);
        // At the start of a number or bracket, a minus sign belongs to that.
        let is_sign = operator == "-"
            && (self.text.is_empty() || self.text.ends_with('(') || self.text.ends_with(' '));
        if is_sign {
            self.text.push('-');
        } else {
            if !self.text.ends_with(' ') && !self.text.is_empty() {
                self.text.push(' ');
            }
            self.text.push_str(operator);
            self.text.push(' ');
        }
    }

    /// Takes off the last digit, bracket or operator. Straight after a reply, it goes back to the line.
    pub fn backspace(&mut self) {
        if self.reply.take().is_some() {
            return;
        }
        for operator in OPERATORS {
            if let Some(rest) = self.text.strip_suffix(&format!(" {operator} ")) {
                self.text = rest.to_owned();
                return;
            }
        }
        self.text.pop();
    }

    /// Takes typed or pasted text. It drops only line ends and other control characters.
    pub fn type_text(&mut self, typed: &str) {
        for character in typed.chars() {
            match character {
                '+' | '-' => self.operator(character.encode_utf8(&mut [0; 4])),
                '*' | '×' => self.operator("×"),
                '/' | '÷' => self.operator("÷"),
                // The operators bring their own spaces.
                ' ' if self.reply.is_some() || self.text.ends_with(' ') => {}
                _ if character.is_control() => {}
                _ if character == 'r' => {
                    self.go_on(true);
                    if !self.text.is_empty() && !self.text.ends_with(' ') {
                        self.text.push(' ');
                    }
                    self.text.push('r');
                }
                _ => self.push(character.encode_utf8(&mut [0; 4])),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(text: &str) -> Line {
        let mut line = Line::default();
        line.type_text(text);
        line
    }

    #[test]
    fn typing_spaces_operators() {
        assert_eq!(typed("2+3*4").text(), "2 + 3 × 4");
        assert_eq!(typed("2 + 3 * 4").text(), "2 + 3 × 4");
        assert_eq!(typed("2+3*4/5").to_send(), "2 + 3 * 4 / 5");
        assert_eq!(typed("-7/2").text(), "-7 ÷ 2");
        assert_eq!(typed("3--2").text(), "3 - -2");
        assert_eq!(typed("(-5)").text(), "(-5)");
        assert_eq!(typed("7 rem 2").text(), "7 rem 2");
        assert_eq!(typed("7rem 2").text(), "7 rem 2");
        assert_eq!(typed("2++3").to_send(), "2 + + 3");
        assert_eq!(typed("1\n2\t").text(), "12");
    }

    #[test]
    fn backspace_takes_one_thing() {
        let mut line = typed("12+3");
        line.backspace();
        assert_eq!(line.text(), "12 + ");
        line.backspace();
        assert_eq!(line.text(), "12");
        line.operator("rem");
        line.backspace();
        assert_eq!(line.text(), "12");
        line.backspace();
        line.backspace();
        line.backspace();
        assert_eq!(line.text(), "");
    }

    #[test]
    fn a_reply_is_gone_on_from() {
        let asked = || {
            let mut line = typed("2+3");
            line.show(Ok("5".into()));
            line
        };
        let mut line = asked();
        line.operator("×");
        assert_eq!(line.text(), "5 × ");
        let mut line = asked();
        line.operator("-");
        assert_eq!(line.text(), "5 - ");
        let mut line = asked();
        line.push("7");
        assert_eq!(line.text(), "7");
        let mut line = asked();
        line.backspace();
        assert_eq!((line.text(), line.reply()), ("2 + 3", None));
        let mut line = asked();
        line.show(Ok("Error: too large".into()));
        line.operator("+");
        assert_eq!(line.text(), "+ ");
    }
}
