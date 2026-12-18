# Copyright 2026 Herath M W I Herath. SPDX-License-Identifier: AGPL-3.0-or-later
"""The mistakes that tests/planted_mistakes.py puts in copies of the core. Each is a list of (file, old, new)."""

DOCUMENT, MARKDOWN, MAIN = 'src/document.rt', 'src/markdown.rt', 'src/main.rt'
SAVING = 'src/saving.rt'
COMMAND, REPLY = 'src/command.rt', 'src/reply.rt'
MISTAKES = {
    'untouched': [],
    'insert_puts_text_one_place_late': [(DOCUMENT, 'self.replace(at, 0, with_marks', 'self.replace(if at < len { at + 1 } else { at }, 0, with_marks')],
    'insert_ignores_the_marks': [(DOCUMENT, 'cells.push(Cell { letter, marks });', 'cells.push(Cell { letter, marks: Marks { bold: false, italic: false } });')],
    'insert_accepts_one_place_too_far': [(DOCUMENT, 'if at > len {', 'if at > len + 1 {')],
    'delete_forgets_one_character': [(DOCUMENT, 'self.replace(from, to - from, Vec::new());', 'self.replace(from, if to - from > 3 { to - from - 1 } else { to - from }, Vec::new());')],
    'bold_clears_italic': [(DOCUMENT, 'Marks { bold: on, italic: cell.marks.italic }', 'Marks { bold: on, italic: false }')],
    'undo_works_only_once': [(DOCUMENT, '        self.undone.push(change);\n', '        self.undone.push(change);\n        self.done.clear();\n')],
    'a_new_edit_keeps_the_redo_list': [(DOCUMENT, '        self.undone.clear();\n', '        let kept = self.undone.pop();\n        self.undone.clear();\n        if let Some(change) = kept {\n            self.undone.push(change);\n        }\n')],
    'backslashes_are_not_escaped': [(MARKDOWN, "if cell.letter == '*' || cell.letter == '\\\\' {", "if cell.letter == '*' {")],
    'last_marks_are_not_closed': [(MARKDOWN, '    push_stars(&mut text, marks, PLAIN);\n', '')],
    'four_stars_are_accepted': [(MARKDOWN, 'if stars >= 3 {', 'if stars >= 4 {')],
    'a_failed_open_empties_the_document': [(MAIN, '            Err(problem) => explain(problem),', '            Err(problem) => {\n                *editor = Editor::open(Vec::new());\n                explain(problem)\n            }')],
    'save_says_ok_though_the_disk_is_full': [(MAIN, '        unsafe { linux::close(file) };\n        return discard(path, letter, refused(error));', '        unsafe { linux::close(file) };\n        return discard(path, letter, { let _ = refused(error); Vec::from(b"ok") });')],
    'save_leaves_out_the_end_of_the_file': [(MAIN, 'write_all(file, text)?;', 'write_all(file, text.split_at(if text.len() > 100 { text.len() - 1 } else { text.len() }).0)?;')],
    'a_file_that_was_not_written_replaces_the_old_one': [(MAIN, '    write_all(file, text)?;\n    flush(file)\n', '    let _ = write_all(file, text);\n    flush(file)\n')],
    'the_old_file_is_replaced_before_the_flush': [(MAIN, '    write_all(file, text)?;\n    flush(file)\n', '    write_all(file, text)\n')],
    'the_temporary_file_stays_after_an_error': [(MAIN, 'linux::unlink(&temporary(path, letter));', "linux::unlink(&temporary(path, if letter < 98 { letter } else { b'a' }));")],
    'a_failed_save_removes_the_old_file': [(MAIN, 'linux::unlink(&temporary(path, letter));', 'let _ = temporary(path, letter);\n    linux::unlink(&string(path));')],
    'the_temporary_file_is_in_another_folder': [(SAVING, 'let mut name = folder(path);\n    name.extend_from_slice', 'let mut name = Vec::new();\n    name.extend_from_slice')],
    'a_failed_rename_counts_as_saved': [(MAIN, '&string(path))) {\n        return discard(path, letter, refused(error));', '&string(path))) {\n        return discard(path, letter, { let _ = refused(error); Vec::from(b"ok") });')],
    'the_new_file_loses_the_old_ones_rights': [(MAIN, 'checked(linux::fchmod(file, rights))', 'checked(linux::fchmod(file, rights & 0o700))')],
    'a_read_only_file_is_replaced': [(SAVING, 'let low = facts[24];', 'let low = facts[24] | 128;')],
    'replies_do_not_escape_new_lines': [(REPLY, "if byte == b'\\n' {", "if byte == b'\\r' {")],
    'redo_is_taken_for_undo': [(COMMAND, 'return alone(Command::Redo, &rest);', 'return alone(Command::Undo, &rest);')],
    # Here the rules have the same mistake as the code. So the claims have to notice.
    'rules_and_code_lose_backslashes': [
        (MARKDOWN, "if cell.letter == '*' || cell.letter == '\\\\' {", "if cell.letter == '*' {"),
        ('specs/Markdown.antt', 'needs_escape letter = eqb letter 42 || eqb letter 92', 'needs_escape letter = eqb letter 42')],
    'rules_and_code_let_bold_clear_italic': [
        (DOCUMENT, 'Marks { bold: on, italic: cell.marks.italic }', 'Marks { bold: on, italic: false }'),
        ('specs/Document.antt', 'record { bold = on; italic = marks.italic }', 'record { bold = on; italic = false }'),
        ('specs/Document.antt', 'from std.Bool use Bool, cond, ◌&&◌', 'from std.Bool use Bool, cond, false, ◌&&◌')],
    'rules_and_code_add_a_line_to_the_file': [
        (MAIN, '    let text = markdown::write(&editor.cells);\n', "    let mut text = markdown::write(&editor.cells);\n    text.push(b'\\n');\n"),
        ('specs/Story.antt', 'begins_to_store s path None letter file = stores s path letter file (write s.now)', 'begins_to_store s path None letter file = stores s path letter file (write s.now ++ [ 10 ])'),
        ('specs/Story.antt', '→ Story after unread (stores s path letter file (write s.now))', '→ Story after unread (stores s path letter file (write s.now ++ [ 10 ]))')],
    'rules_and_code_use_another_folder': [
        (SAVING, 'let mut name = folder(path);\n    name.extend_from_slice', 'let mut name = Vec::new();\n    name.extend_from_slice'),
        ('specs/Saving.antt', 'temporary path letter = folder path ++ (bytes ".slate-save-" ++ [ letter ])', 'temporary path letter = bytes ".slate-save-" ++ [ letter ]')],
}
