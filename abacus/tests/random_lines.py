# Copyright 2026 Herath M W I Herath. SPDX-License-Identifier: AGPL-3.0-or-later
"""Compares the engine with an independent Python reading of the spec, on random lines."""
import random, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
engine = Path(__file__).resolve().parents[2] / 'bin' / 'abacus-engine'
count = int(sys.argv[1]) if len(sys.argv) > 1 else 10000
seed = int(sys.argv[2]) if len(sys.argv) > 2 else random.randrange(10**9)
print('seed', seed)
LOW, HIGH = -2**63, 2**63 - 1
class Bad(Exception): pass
def lex(s):
    out, i = [], 0
    while i < len(s):
        if s[i] == ' ': i += 1; continue
        m = re.compile(r'[0-9]+|rem|[-+*/()]').match(s, i)
        if not m: raise Bad
        out.append(m.group()); i = m.end()
    return out
def parse(ts):
    pos = 0
    def peek(): return ts[pos] if pos < len(ts) else None
    def take():
        nonlocal pos; pos += 1; return ts[pos-1] if pos <= len(ts) else None
    def factor():
        t = take()
        if t is None: raise Bad
        if t.isdigit(): return ('n', int(t))
        if t == '(':
            x = total()
            if take() != ')': raise Bad
            return x
        if t == '-':
            u = take()
            if u is None: raise Bad
            if u.isdigit(): return ('n', -int(u))
            if u == '(':
                x = total()
                if take() != ')': raise Bad
                return ('neg', x)
        raise Bad
    def chain(sub, ops):
        x = sub()
        while peek() in ops: op = take(); x = (op, x, sub())
        return x
    def total(): return chain(lambda: chain(factor, ('*', '/', 'rem')), ('+', '-'))
    x = total()
    if pos != len(ts): raise Bad
    return x
class Err(Exception): pass
def ok(n):
    if not LOW <= n <= HIGH: raise Err('Error: too large')
    return n
def ev(t):
    if t[0] == 'n': return ok(t[1])
    if t[0] == 'neg': return ok(-ev(t[1]))
    a = ev(t[1]); b = ev(t[2]); op = t[0]
    if op == '+': return ok(a + b)
    if op == '-': return ok(a - b)
    if op == '*': return ok(a * b)
    if b == 0: raise Err('Error: divide by zero')
    q = abs(a) // abs(b)
    if (a < 0) != (b < 0): q = -q
    return ok(q) if op == '/' else ok(a - q * b)
def expected(s):
    try: return str(ev(parse(lex(s))))
    except Bad: return 'Error: cannot read'
    except Err as e: return e.args[0]
r = random.Random(seed)
NUM = ['0','1','2','3','7','10','007','9223372036854775807','9223372036854775808','9223372036854775809','3037000500','4611686018427387904','99999999999999999999999999','18446744073709551616']
def sp(): return r.choice(['', '', ' ', '  '])
def gen(d):
    k = r.random()
    if d == 0 or k < .3: return (r.choice(['', '', '-', '- ']) + (r.choice(NUM) if r.random() < .5 else str(r.randrange(100))))
    if k < .5: return r.choice(['', '-']) + '(' + sp() + gen(d-1) + sp() + ')'
    return gen(d-1) + sp() + r.choice(['+','-','*','/','rem']) + sp() + gen(d-1)
def line():
    s = gen(r.randrange(5))
    if r.random() < .3:
        i = r.randrange(len(s) + 1); s = s[:i] + r.choice([' ', '-', '+', '(', ')', 'r', 're', 'rem', 'x', '5', '', '\t', '\r', '.', '\x00', 'é']) + s[i + r.randrange(2):]
    return s
def ask(s):
    p = subprocess.run([engine], input=s.encode() + r.choice([b'', b'\n', b'\nleft over']), capture_output=True, timeout=20)
    return p.returncode, p.stdout.decode()
lines = ['', ' ', '(' * 50000, '(' * 50000 + '1' + ')' * 50000, '-(' * 30001 + '1' + ')' * 30001, '1+' * 40000 + '1', '-9223372036854775808 rem -1', '-9223372036854775808 / -1', '-(-9223372036854775808)'] + [line() for _ in range(count)]
kinds, wrong = {}, 0
with ThreadPoolExecutor(16) as pool:
    for s, got in zip(lines, pool.map(ask, lines)):
        want = expected(s) if len(s) < 5000 else {'(' : 'Error: cannot read' if s[-1] == '(' else '1', '-': '-1', '1': '40001'}[s[0]]
        kind = want if want.startswith('E') else 'a number'; kinds[kind] = kinds.get(kind, 0) + 1
        if got != (0, want + '\n'):
            wrong += 1
            if wrong < 10: print('WRONG', repr(s[:100]), got, want)
print(f'{len(lines)} lines, {wrong} wrong; expected replies: {kinds}')
sys.exit(bool(wrong))
