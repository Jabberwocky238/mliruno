#!/usr/bin/env python3
"""The llvm-dialect test modules of mlirllvm's machine-code tests as LLVM IR: the subset they use
(functions, constants, integer and float arithmetic, compares, select, casts, a one-index
getelementptr, load, store, alloca, direct calls, br / cond_br with block arguments as phis,
return, unreachable). A function with the `stencil` attribute gets the `"stencil"` string
attribute.

usage: mlir_to_ll.py IN.mlir > OUT.ll
"""
import re
import sys

TYPE = re.compile(r'!llvm\.ptr')


def ty(t):
    t = t.strip()
    t = TYPE.sub('ptr', t)
    return {'f64': 'double', 'f32': 'float', 'f16': 'half'}.get(t, t)


def const(v, t):
    v = v.strip()
    if t in ('double', 'float'):
        f = float(v)
        if t == 'float':
            import struct
            f = struct.unpack('f', struct.pack('f', f))[0]
        import struct
        return '0x%016X' % struct.unpack('<Q', struct.pack('<d', f))[0]
    if v in ('true', 'false'):
        return v
    return str(int(v, 0))


def split_args(s):
    out, depth, cur = [], 0, ''
    for c in s:
        if c in '([{<':
            depth += 1
        elif c in ')]}>':
            depth -= 1
        if c == ',' and depth == 0:
            out.append(cur.strip())
            cur = ''
        else:
            cur += c
    if cur.strip():
        out.append(cur.strip())
    return out


def parse(src):
    funcs = []
    cur = None
    for raw in src.splitlines():
        line = raw.split('//')[0].strip()
        if not line or line in ('module {',):
            continue
        m = re.match(r'llvm\.func @(\w[\w.]*)\((.*?)\)(?: -> (\S+))?( attributes \{(.*)\})?\s*(\{)?$', line)
        if m:
            name, params, ret, _, attrs, body = m.groups()
            cur = {'name': name, 'ret': ty(ret) if ret else 'void', 'params': [], 'blocks': [], 'attrs': attrs or '', 'body': bool(body)}
            for p in split_args(params):
                if ':' in p:
                    n, t = p.split(':', 1)
                    cur['params'].append((n.strip(), ty(t)))
                else:
                    cur['params'].append((None, ty(p)))
            funcs.append(cur)
            if body:
                cur['blocks'].append({'name': 'entry', 'args': [], 'ops': []})
            else:
                cur = None
            continue
        if line == '}':
            cur = None
            continue
        if cur is None:
            continue
        m = re.match(r'\^(\w+)(?:\((.*)\))?:$', line)
        if m:
            args = []
            for a in split_args(m.group(2) or ''):
                n, t = a.split(':', 1)
                args.append((n.strip(), ty(t)))
            cur['blocks'].append({'name': m.group(1), 'args': args, 'ops': []})
            continue
        cur['blocks'][-1]['ops'].append(line)
    return funcs


def succ(s):
    """`^b(%x, %y : i64, i64)` -> (b, [%x, %y])"""
    m = re.match(r'\^(\w+)(?:\((.*?)\s*:\s*[^)]*\))?$', s.strip())
    vals = [v.strip() for v in (m.group(2) or '').split(',') if v.strip()]
    return m.group(1), vals


CONSTS = {}


def convert(f):
    CONSTS.clear()
    if not f['body']:
        params = ', '.join(t for _, t in f['params'])
        return 'declare %s @%s(%s)\n' % (f['ret'], f['name'], params)
    types = {n: t for n, t in f['params']}
    for b in f['blocks']:
        types.update(dict(b['args']))
    incoming = {b['name']: [] for b in f['blocks']}  # block -> [(pred, vals)]
    lines = {}
    for b in f['blocks']:
        out = []
        for op in b['ops']:
            l = op_ll(op, types, b['name'], incoming)
            if l is not None:
                out.append(l)
        lines[b['name']] = out
    params = ', '.join('%s %s' % (t, n) for n, t in f['params'])
    attrs = ' "stencil"' if 'stencil' in f['attrs'] else ''
    text = 'define %s @%s(%s)%s {\n' % (f['ret'], f['name'], params, attrs)
    for b in f['blocks']:
        text += '%s:\n' % b['name']
        for k, (n, t) in enumerate(b['args']):
            ins = ', '.join('[ %s, %%%s ]' % (vals[k], p) for p, vals in incoming[b['name']])
            text += '  %s = phi %s %s\n' % (n, t, ins)
        for l in lines[b['name']]:
            text += '  %s\n' % l
    text += '}\n'
    # constants written where they are used
    return re.sub(r'%\w+\b', lambda m: CONSTS.get(m.group(0), m.group(0)), text)


def op_ll(op, types, block, incoming):
    m = re.match(r'(%\w+) = (.*)$', op)
    res, rhs = (m.group(1), m.group(2)) if m else (None, op)

    def setty(t):
        types[res] = t
        return t

    m = re.match(r'llvm\.mlir\.constant\((.*?) : (\S+)\) : (\S+)$', rhs)
    if m:
        t = setty(ty(m.group(3)))
        CONSTS[res] = const(m.group(1), t)
        return None
    m = re.match(r'llvm\.(add|sub|mul|and|or|xor|shl|lshr|ashr|sdiv|udiv|srem|urem|fadd|fsub|fmul|fdiv) (%\w+), (%\w+) : (\S+)$', rhs)
    if m:
        t = setty(ty(m.group(4)))
        return '%s = %s %s %s, %s' % (res, m.group(1), t, m.group(2), m.group(3))
    m = re.match(r'llvm\.fneg (%\w+) : (\S+)$', rhs)
    if m:
        t = setty(ty(m.group(2)))
        return '%s = fneg %s %s' % (res, t, m.group(1))
    m = re.match(r'llvm\.(icmp|fcmp) "(\w+)" (%\w+), (%\w+) : (\S+)$', rhs)
    if m:
        setty('i1')
        return '%s = %s %s %s %s, %s' % (res, m.group(1), m.group(2), ty(m.group(5)), m.group(3), m.group(4))
    m = re.match(r'llvm\.select (%\w+), (%\w+), (%\w+) : i1, (\S+)$', rhs)
    if m:
        t = setty(ty(m.group(4)))
        return '%s = select i1 %s, %s %s, %s %s' % (res, m.group(1), t, m.group(2), t, m.group(3))
    m = re.match(r'llvm\.(zext|sext|trunc|sitofp|uitofp|fptosi|fptoui|fpext|fptrunc|bitcast|inttoptr|ptrtoint) (%\w+) : (\S+) to (\S+)$', rhs)
    if m:
        t = setty(ty(m.group(4)))
        return '%s = %s %s %s to %s' % (res, m.group(1), ty(m.group(3)), m.group(2), t)
    m = re.match(r'llvm\.getelementptr (%\w+)\[(.*?)\] : \(.*?\) -> !llvm\.ptr, (\S+)$', rhs)
    if m:
        setty('ptr')
        idx = m.group(2).strip()
        if idx.startswith('%'):
            it = types[idx]
            return '%s = getelementptr %s, ptr %s, %s %s' % (res, ty(m.group(3)), m.group(1), it, idx)
        return '%s = getelementptr %s, ptr %s, i64 %s' % (res, ty(m.group(3)), m.group(1), idx)
    m = re.match(r'llvm\.load (%\w+) : !llvm\.ptr -> (\S+)$', rhs)
    if m:
        t = setty(ty(m.group(2)))
        return '%s = load %s, ptr %s' % (res, t, m.group(1))
    m = re.match(r'llvm\.store (%\w+), (%\w+) : (\S+), !llvm\.ptr$', rhs)
    if m:
        return 'store %s %s, ptr %s' % (ty(m.group(3)), m.group(1), m.group(2))
    m = re.match(r'llvm\.alloca (%\w+) x (\S+) : \((\S+)\) -> !llvm\.ptr$', rhs)
    if m:
        setty('ptr')
        return '%s = alloca %s, %s %s' % (res, ty(m.group(2)), ty(m.group(3)), m.group(1))
    m = re.match(r'llvm\.call @([\w.]+)\((.*?)\) : \((.*?)\) -> (.*)$', rhs)
    if m:
        args = [a for a in split_args(m.group(2))]
        ats = [ty(t) for t in split_args(m.group(3))]
        rt = ty(m.group(4)) if m.group(4).strip() != '()' else 'void'
        call = 'call %s @%s(%s)' % (rt, m.group(1), ', '.join('%s %s' % (t, a) for t, a in zip(ats, args)))
        if res:
            setty(rt)
            return '%s = %s' % (res, call)
        return call
    m = re.match(r'llvm\.br (.*)$', rhs)
    if m:
        b, vals = succ(m.group(1))
        incoming[b].append((block, vals))
        return 'br label %%%s' % b
    m = re.match(r'llvm\.cond_br (%\w+), (\^\w+(?:\([^)]*\))?), (\^\w+(?:\([^)]*\))?)$', rhs)
    if m:
        t, tv = succ(m.group(2))
        e, ev = succ(m.group(3))
        incoming[t].append((block, tv))
        incoming[e].append((block, ev))
        return 'br i1 %s, label %%%s, label %%%s' % (m.group(1), t, e)
    m = re.match(r'llvm\.return(?: (%\w+) : (\S+))?$', rhs)
    if m:
        if m.group(1):
            return 'ret %s %s' % (ty(m.group(2)), m.group(1))
        return 'ret void'
    if rhs == 'llvm.unreachable':
        return 'unreachable'
    raise SystemExit('not converted: %s' % op)


def main():
    src = open(sys.argv[1]).read()
    out = []
    for f in parse(src):
        out.append(convert(f))
    sys.stdout.write('\n'.join(out))


main()
