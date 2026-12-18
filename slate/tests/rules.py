# Copyright 2026 Herath M W I Herath. SPDX-License-Identifier: AGPL-3.0-or-later
"""The rules of the word processor, written a second time in Python, without looking at the core's code.

A document is a list of (character, bold, italic). `Model.reply` answers one command line as the core should.
"""
import os
import stat

PUNCTUATION = set('!"#$%&\'()*+,-./:;<=>?@[\\]^_`{|}~')
MARKS = {'plain': (False, False), 'bold': (True, False), 'italic': (False, True), 'both': (True, True)}


def write_markdown(document):
    """Closes or opens marks with stars wherever they change, and hides the stars and backslashes of the text."""
    out, bold, italic = [], False, False
    for letter, b, i in document + [('', False, False)]:
        out.append('*' * (2 * (b != bold) + (i != italic)))
        out.append('\\' + letter if letter and letter in '*\\' else letter)
        bold, italic = b, i
    return ''.join(out).encode()


def read_markdown(content):
    """Gives a document, or the error's text."""
    try:
        text = content.decode('utf-8')
    except UnicodeDecodeError:
        return 'error: the file is not text in UTF-8'
    document, bold, italic, at = [], False, False, 0
    while at < len(text):
        if text[at] == '*':
            end = at
            while end < len(text) and text[end] == '*':
                end += 1
            if end - at > 3:
                return 'error: the file has more than three stars in a row'
            bold ^= end - at >= 2
            italic ^= (end - at) % 2 == 1
            at = end
            continue
        if text[at] == '\\' and at + 1 < len(text) and text[at + 1] in PUNCTUATION:
            at += 1
        elif text[at] == '\\' and at + 1 < len(text):
            # A plain backslash. The character after it is plain too, and it is no punctuation.
            document.append(('\\', bold, italic))
            at += 1
        document.append((text[at], bold, italic))
        at += 1
    if bold or italic:
        return 'error: the file has a bold or italic that never ends'
    return document


def one_line(text):
    return text.replace('\\', '\\\\').replace('\n', '\\n')


def many_lines(text):
    """Undoes `one_line`, or gives None."""
    out, at = [], 0
    while at < len(text):
        if text[at] == '\\':
            at += 1
            if text[at:at + 1] not in ('n', '\\') or at >= len(text):
                return None
            out.append('\n' if text[at] == 'n' else '\\')
        else:
            out.append(text[at])
        at += 1
    return ''.join(out)


def number(text):
    return int(text) if text and all(c in '0123456789' for c in text) and int(text) < 10 ** 17 else None


class NotReplaceable(Exception):
    pass


def save(path, content):
    """Only the outcome counts here: a new file takes the old one's place, and keeps its rights."""
    folder, name = path[:path.rfind('/') + 1], f'other-save-{os.getpid()}'
    rights = None
    if os.path.exists(path):
        mode = os.stat(path).st_mode
        if not stat.S_ISREG(mode) or not mode & 0o200:
            raise NotReplaceable
        rights = mode & 0o777
    with open(folder + name, 'xb') as file:
        file.write(content)
        if rights is not None:
            os.fchmod(file.fileno(), rights)
    try:
        os.rename(folder + name, path)
    except OSError:
        os.remove(folder + name)
        raise


class Model:
    def __init__(self):
        self.document, self.past, self.future = [], [], []

    def change(self, document):
        self.past.append(self.document)
        self.document, self.future = document, []
        return 'ok'

    def reply(self, line):
        cannot, outside = 'error: cannot read the command', 'error: outside the document'
        now, size = self.document, len(self.document)
        word, _, rest = line.partition(' ')
        if line == 'show':
            marks = ''.join('-bix'[b + 2 * i] for _, b, i in now)
            return f'document {marks} ' + one_line(''.join(c for c, _, _ in now))
        if line == 'undo':
            if not self.past:
                return 'error: nothing to undo'
            self.future.append(now)
            self.document = self.past.pop()
            return 'ok'
        if line == 'redo':
            if not self.future:
                return 'error: nothing to redo'
            self.past.append(now)
            self.document = self.future.pop()
            return 'ok'
        if word == 'insert':
            marks, _, rest = rest.partition(' ')
            at, _, text = rest.partition(' ')
            at, text = number(at), many_lines(text)
            if marks not in MARKS or at is None or text is None:
                return cannot
            if at > size:
                return outside
            return self.change(now[:at] + [(c, *MARKS[marks]) for c in text] + now[at:])
        if word in ('delete', 'set'):
            if word == 'set':
                mark, _, rest = rest.partition(' ')
                on, _, rest = rest.partition(' ')
                if mark not in ('bold', 'italic') or on not in ('on', 'off'):
                    return cannot
            start, _, end = rest.partition(' ')
            start, end = number(start), number(end)
            if start is None or end is None:
                return cannot
            if not start <= end <= size:
                return outside
            if word == 'delete':
                return self.change(now[:start] + now[end:])
            on = on == 'on'
            middle = [(c, on, i) if mark == 'bold' else (c, b, on) for c, b, i in now[start:end]]
            return self.change(now[:start] + middle + now[end:])
        if word in ('open', 'save') and ' ' in line:
            path = many_lines(rest)
            if path is None:
                return cannot
            if '\0' in path or len(path.encode()) > 4095:
                return 'error: not a usable path'
            if word == 'save' and len(path[:path.rfind('/') + 1].encode()) >= 4000:
                return 'error: not a usable path'
            try:
                if word == 'save':
                    save(path, write_markdown(now))
                    return 'ok'
                with open(path, 'rb') as file:
                    document = read_markdown(file.read())
            except NotReplaceable:
                return 'error: the old file is read-only, or not an ordinary file'
            except OSError as error:
                return f'error: Linux refused, number {error.errno}'
            if isinstance(document, str):
                return document
            self.document, self.past, self.future = document, [], []
            return 'ok'
        return cannot
