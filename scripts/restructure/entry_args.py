#!/usr/bin/env python3
"""Phase 4 step 2c: entry-block arguments a custom form writes before its region.

`let r = p.region()?; .. args.push(p.new_arg(n, t, loc)); .. p.set_entry_args(r, args);` (the
arguments made after the region was read, its uses resolved by name later) becomes
`.. args.push((Str::from(n), t, loc)); let r = p.region_with_entry(args)?; ..`: the arguments are in
scope while the region is read. Lines between that read the region or what follows it in the text
stay after it. `close_region` now returns `R<()>`.

Usage: entry_args.py files...
"""
import re
import sys
from pathlib import Path


def convert(path):
    lines = Path(path).read_text().split('\n')
    out = []
    i = 0
    changed = False
    while i < len(lines):
        m = re.match(r'(\s*)let (\w+) = p\.region\(\)\?;\s*$', lines[i])
        if m:
            indent, r = m.groups()
            j = i + 1
            while j < len(lines) and not re.search(r'p\.set_entry(?:_args)?\(' + r + r',', lines[j]) and not re.match(r'\s*let \w+ = p\.region\(\)\?;', lines[j]) and j < i + 30:
                j += 1
            if j < len(lines) and re.search(r'p\.set_entry(?:_args)?\(' + r + r',', lines[j]):
                sm = re.search(r'p\.set_entry(?:_args)?\(' + r + r',\s*(.+)\);\s*$', lines[j])
                args = sm.group(1)
                before, after = [], []
                for l in lines[i + 1:j]:
                    if re.search(r'\b' + r + r'\b', l) or 'opt_dict' in l or 'attrs' in l:
                        after.append(l)
                    else:
                        before.append(l)
                before = [re.sub(r'p\.new_arg\(([^,]+), (.+), ([^,()]+|[a-z_]+)\)', r'(Str::from(\1), \2, \3)', l) for l in before]
                out += before
                out.append(f'{indent}let {r} = p.region_with_entry({args})?;')
                out += after
                i = j + 1
                changed = True
                continue
        out.append(lines[i])
        i += 1
    s = '\n'.join(out)
    s2 = re.sub(r'(p\.close_region\([^;]*\));', r'\1?;', s)
    s2 = s2.replace(')?;?;', ')?;')
    if s2 != Path(path).read_text():
        Path(path).write_text(s2)
        return True
    return False


if __name__ == '__main__':
    n = sum(convert(f) for f in sys.argv[1:])
    print(f'{n} files changed')
