#!/usr/bin/env python3
"""Phase 4 step 2c: hand-written `Parse` impls of mlirformat's op files read into SSA.

`impl Parse for X<'_> { fn parse(p: &mut Parser<'_, '_>) -> R<Self> { .. let op = X { .. }; Self::owned(op, p) } }`
becomes `impl<'a> Parse<'a> for X<'a> { fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> }`
returning the struct of its properties alone and an `OperationState` of the operand, result,
successor and region groups in the order `#[mlir::op]` declares them (as the struct's fields).

Usage: parse_into_ssa.py [files...]   (default: every op file under crates/mlirformat/src/dialects)
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2] / 'crates/mlirformat/src/dialects'


def matching(s, i, open_, close):
    """index just past the bracket closing the one at s[i]"""
    depth = 0
    j = i
    in_str = None
    while j < len(s):
        c = s[j]
        if in_str:
            if c == '\\':
                j += 2
                continue
            if c == in_str:
                in_str = None
        elif c == '"':
            in_str = '"'
        elif c == '\'' and j + 2 < len(s) and (s[j + 2] == '\'' or (s[j + 1] == '\\')):
            # char literal
            k = s.index('\'', j + 2 if s[j + 1] == '\\' else j + 1)
            j = k + 1
            continue
        elif c in '([{':
            depth += 1
        elif c in ')]}':
            depth -= 1
            if depth == 0:
                return j + 1
        j += 1
    raise ValueError('unbalanced')


def split_top(body, sep=','):
    out, depth, cur, in_str, i = [], 0, '', None, 0
    while i < len(body):
        c = body[i]
        if in_str:
            cur += c
            if c == '\\':
                cur += body[i + 1]
                i += 2
                continue
            if c == in_str:
                in_str = None
        elif c == '"':
            in_str = '"'
            cur += c
        elif c in '([{<' and not (c == '<' and depth == 0 and False):
            if c != '<':
                depth += 1
            cur += c
        elif c in ')]}':
            depth -= 1
            cur += c
        elif c == sep and depth == 0:
            out.append(cur)
            cur = ''
        else:
            cur += c
        i += 1
    if cur.strip():
        out.append(cur)
    return [x.strip() for x in out if x.strip()]


def struct_fields(s, name):
    m = re.search(r'#\[mlir::op\((.*?)\)\]\s*pub struct ' + name + r"\b(?:<'a>)?\s*\{", s, re.S)
    if not m:
        return None, None
    op_args = m.group(1)
    results = []
    rm = re.search(r'\bresults\(([^)]*)\)', op_args)
    if rm:
        results = [r.strip() for r in rm.group(1).split(',') if r.strip()]
    start = m.end() - 1
    body = s[start + 1:matching(s, start, '{', '}') - 1]
    fields = []
    attrs = []
    for line in body.split('\n'):
        t = line.strip()
        if not t or t.startswith('//'):
            continue
        if t.startswith('#['):
            attrs.append(t)
            continue
        fm = re.match(r'pub\s+(\w+)\s*:\s*(.+?),?$', t)
        if fm:
            fields.append((fm.group(1), fm.group(2).rstrip(','), attrs))
        attrs = []
    return fields, results


def kind(fname, ty, attrs, results):
    a = ' '.join(attrs)
    if '#[slot' in a:
        sm = re.search(r'#\[slot\((\w+)', a)
        return 'operand', (sm.group(1) if sm else None)
    if '#[successor' in a:
        return 'successor', None
    if 'RegionId' in ty:
        return 'region', None
    if fname in results:
        return 'result', None
    if fname in ('attrs', 'loc'):
        return fname, None
    if '#[attr' in a:
        return 'prop', None
    if re.fullmatch(r"(Vec<|Option<)?(crate::)?Type<'a>>?", ty) or '#[dtype' in a:
        return 'tyvar', None
    return 'prop', None


def group(k, local, ty):
    many = ty.startswith('Vec<') or ty.startswith('Option<') or ty.startswith('SmallVec<')
    if k == 'operand':
        return f'.operands({local})' if many else f'.operand({local})'
    if k == 'successor':
        return f'.successors({local})' if many else f'.successor({local})'
    if k == 'result':
        return f'.results({local})' if many else f'.result({local})'
    if k == 'region':
        if ty.startswith('Vec<'):
            return f'.regions({local}.len() as u32)'
        if ty.startswith('Option<'):
            return f'.regions(u32::from({local}.is_some()))'
        return '.region()'


HEADER = re.compile(r"impl(?:<'a>)? (?:crate::op::)?Parse for (\w+)<'(?:_|a)> \{\n(\s*)fn parse\(p: &mut Parser<'(?:_|a), '_>\) -> R<Self> \{")


def convert(path):
    s = path.read_text()
    if 'Self::owned(op, p)' not in s:
        return False
    hm = HEADER.search(s)
    done = re.search(r"impl<'a> Parse<'a> for (\w+)<'a> \{", s)
    if not hm and not done:
        print(f'{path}: no header', file=sys.stderr)
        return False
    name = (hm or done).group(1)
    fields, results = struct_fields(s, name)
    if fields is None:
        print(f'{path}: no struct {name}', file=sys.stderr)
        return False
    decl = {f: (ty, kind(f, ty, at, results)) for f, ty, at in fields}
    if hm:
      s = s[:hm.start()] + f"impl<'a> Parse<'a> for {name}<'a> {{\n{hm.group(2)}fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {{" + s[hm.end():]
    # each `let op = Name { .. }; ... Self::owned(op, p)`
    pos = 0
    while 'Self::owned(op, p)' in s[pos:]:
        lm = re.compile(r'(\n(\s*))let (mut )?op =\s*' + name + r' \{').search(s, pos)
        if not lm:
            break
        indent = lm.group(2)
        b = lm.end() - 1
        e = matching(s, b, '{', '}')
        inner = s[b + 1:e - 1]
        items = split_top(inner)
        exprs = []
        base = None
        for it in items:
            if it.startswith('..'):
                base = it
                continue
            if ':' in it and not it.startswith('::') and re.match(r'\w+\s*:', it) and not re.match(r'\w+::', it):
                f, ex = it.split(':', 1)
                exprs.append((f.strip(), ex.strip()))
            else:
                exprs.append((it, it))
        locals_ = {f: f'__{f}' for f, _ in exprs}
        lines = []
        if exprs:
            pat = ', '.join(locals_[f] for f, _ in exprs)
            val = ', '.join(ex for _, ex in exprs)
            lines.append(f'let ({pat},) = ({val},);')
        props = []
        groups = {'operand': [], 'result': [], 'successor': [], 'region': []}
        typing = []
        set_attrs = set_loc = None
        for f, (ty, (k, tv)) in decl.items():
            if f not in locals_:
                continue
            l = locals_[f]
            if k == 'prop':
                props.append(f'{f}: {l}')
            elif k == 'attrs':
                set_attrs = l
            elif k == 'loc':
                set_loc = l
            elif k in groups:
                if k == 'operand' and tv and tv in locals_ and tv in decl:
                    tty = decl[tv][0]
                    if ty == 'ValueId' and tty.startswith('Type'):
                        typing.append(f'p.typed({l}, {locals_[tv]}.clone());')
                    elif ty.startswith('Vec<') and tty.startswith('Vec<'):
                        typing.append(f'for (v, t) in {l}.iter().zip(&{locals_[tv]}) {{ p.typed(*v, t.clone()); }}')
                groups[k].append(group(k, l, ty))
        set_attrs = set_attrs or locals_.get('attrs')
        set_loc = set_loc or locals_.get('loc')
        lines += typing
        props_s = ', '.join(props + ['..Default::default()'])
        lines.append(f'let op = {name} {{ {props_s} }};')
        chain = ''.join(groups['operand'] + groups['result'] + groups['successor'] + groups['region'])
        lines.append(f'let mut state = OperationState::default(){chain};')
        if set_attrs:
            lines.append(f'state.attrs = {set_attrs};')
        if set_loc:
            lines.append(f'state.loc = {set_loc};')
        # the rest up to Self::owned(op, p)
        rest_start = e
        semi = s.index(';', rest_start)
        om = s.index('Self::owned(op, p)', semi)
        middle = s[semi + 1:om]
        new = lm.group(1) + ('\n' + indent).join(lines) + middle + 'Ok((op, state))'
        s = s[:lm.start()] + new + s[om + len('Self::owned(op, p)'):]
        pos = lm.start() + len(new)
    # helpers taking a parser
    s = re.sub(r"fn (\w+)<'(\w+)>\(([^)]*?)p: &mut Parser<'\2, '_>", lambda m: f"fn {m.group(1)}<'{m.group(2)}, O: Registry<'{m.group(2)}>>({m.group(3)}p: &mut Parser<'{m.group(2)}, '_, O>", s)
    s = re.sub(r"fn (\w+)\(([^)]*?)p: &mut Parser<'(_|a), '_>", lambda m: f"fn {m.group(1)}<O: Registry<'a>>({m.group(2)}p: &mut Parser<'a, '_, O>", s)
    if 'use mlircontext::OperationState;' not in s:
        s = s.replace('use super::*;\n', 'use super::*;\nuse crate::Registry;\nuse mlircontext::OperationState;\n', 1)
    path.write_text(s)
    return True


def main():
    files = [Path(a) for a in sys.argv[1:]] or sorted(ROOT.rglob('*.rs'))
    n = sum(convert(f) for f in files)
    print(f'{n} files converted')


if __name__ == '__main__':
    main()
