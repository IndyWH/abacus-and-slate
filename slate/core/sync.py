# Copyright 2026 Herath M W I Herath. SPDX-License-Identifier: AGPL-3.0-or-later
"""Lists the answers of proofs/Calling.antt and proofs/Saving.antt in proofs/Lib.antt, where the checker looks for them."""
import re

lib = open('proofs/Lib.antt').read()
for module in ('Calling', 'Saving'):
    names = re.findall(r'^pub ([\w-]+) \{𝓁\} : needs', open(f'proofs/{module}.antt').read(), re.M)
    lines, line = [], '   '
    for name in names:
        if len(line) + len(name) + 2 > 110:
            lines.append(line)
            line = '   '
        line += f' {name},'
    lines.append(line)
    listed = '\n'.join(lines).rstrip(',')
    lib = re.sub(rf'(proofs\.{module} use\n).*?\n\n', lambda m: m.group(1) + listed + '\n\n', lib, flags=re.S)
open('proofs/Lib.antt', 'w').write(lib)
