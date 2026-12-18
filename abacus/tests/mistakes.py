# Copyright 2026 Herath M W I Herath. SPDX-License-Identifier: AGPL-3.0-or-later
"""The mistakes that tests/planted_mistakes.py puts in copies of the engine. Each is a list of (file, old, new)."""

EVALUATE, REPLY, MAIN = 'src/evaluate.rt', 'src/reply.rt', 'src/main.rt'
MISTAKES = {
    'untouched': [],
    'times_is_done_after_plus': [(EVALUATE, 'Token::Star => product_operator(here, value, Op::Multiply)', 'Token::Star => sum_operator(here, value, Op::Multiply)')],
    'sides_are_swapped': [(EVALUATE, 'combine(op, left, right),', 'combine(op, right, left),')],
    'least_number_rem_minus_one_is_too_large': [(EVALUATE, 'return Outcome::Answer(0);', 'return Outcome::TooLarge;')],
    'least_number_cannot_be_written': [(EVALUATE, 'number <= 9_223_372_036_854_775_808', 'number <= 9_223_372_036_854_775_807')],
    'a_bracket_may_stay_open': [(EVALUATE, 'if outer.len() > 0 {', 'if outer.len() > 1 {')],
    'dividing_by_zero_is_too_large': [(EVALUATE, 'return Outcome::DivideByZero;\n            }\n            checked(a.checked_div(b))', 'return Outcome::TooLarge;\n            }\n            checked(a.checked_div(b))')],
    'another_message': [(REPLY, 'b"Error: too large"', 'b"Error: too big"')],
    'a_short_write_loses_the_rest': [(MAIN, 'bytes = bytes.split_at(written).1;', 'bytes = bytes.split_at(written + (bytes.len() - written)).1;')],
    'no_line_feed': [(MAIN, "    text.push(b'\\n');\n", '')],
    'reading_stops_early': [(MAIN, 'if is_whole || count == 0 {', 'if is_whole || count < 4096 {'), ('proofs/Lib.antt', 'count-eq0', 'count-lt4096')],
    'the_wrong_half_is_kept': [(MAIN, 'buffer.split_at(count).0', 'buffer.split_at(count).1')],
}
