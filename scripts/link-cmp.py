#!/usr/bin/env python3
"""uno-ld 与 ld.lld 逐项比对（SPEC 8.3 / 12.4）：同一组参数分别链接，比较入口、程序头、所有分配地址的节（名字、类型、标志、地址、大小、对齐、entsize、文件偏移、内容）。

用法：scripts/link-cmp.py [--uno 路径] [--lld 路径] [--keep 目录] -- <链接参数...>
  参数原样交给两个链接器（-o 由本脚本给）；两边相同返回 0，否则打印差异返回 1。
  缺省 uno-ld 取 $CARGO_TARGET_DIR（或 target）/debug/uno-ld，ld.lld 取 ~/llvm-project/build-lld/bin/ld.lld。
"""
import os, struct, subprocess, sys, tempfile


def parse(path):
    b = open(path, 'rb').read()
    c64 = b[4] == 2
    if c64:
        e_entry, e_phoff, e_shoff = struct.unpack_from('<QQQ', b, 24)
        e_phentsize, e_phnum, e_shentsize, e_shnum, e_shstrndx = struct.unpack_from('<HHHHH', b, 54)
    else:
        e_entry, e_phoff, e_shoff = struct.unpack_from('<III', b, 24)
        e_phentsize, e_phnum, e_shentsize, e_shnum, e_shstrndx = struct.unpack_from('<HHHHH', b, 42)
    phdrs = []
    for i in range(e_phnum):
        o = e_phoff + i * e_phentsize
        if c64:
            t, fl, off, va, pa, fs, ms, al = struct.unpack_from('<IIQQQQQQ', b, o)
        else:
            t, off, va, pa, fs, ms, fl, al = struct.unpack_from('<IIIIIIII', b, o)
        phdrs.append((t, fl, off, va, pa, fs, ms, al))
    shdrs = []
    for i in range(e_shnum):
        o = e_shoff + i * e_shentsize
        if c64:
            nm, t, fl, ad, off, sz, _, _, al, es = struct.unpack_from('<IIQQQQIIQQ', b, o)
        else:
            nm, t, fl, ad, off, sz, _, _, al, es = struct.unpack_from('<IIIIIIIIII', b, o)
        shdrs.append((nm, t, fl, ad, off, sz, al, es))
    stro = shdrs[e_shstrndx][4] if shdrs else 0
    name = lambda n: b[stro + n:b.index(b'\0', stro + n)].decode()
    secs = []
    for nm, t, fl, ad, off, sz, al, es in shdrs:
        if fl & 2:  # SHF_ALLOC
            data = b'' if t == 8 else b[off:off + sz]
            secs.append((name(nm), t, fl, ad, sz, al, es, off, data))
    return e_entry, phdrs, secs


PT = {1: 'LOAD', 2: 'DYNAMIC', 3: 'INTERP', 4: 'NOTE', 6: 'PHDR', 7: 'TLS', 0x6474e550: 'GNU_EH_FRAME', 0x6474e551: 'GNU_STACK', 0x6474e552: 'GNU_RELRO'}


def main():
    a = sys.argv[1:]
    uno = os.path.join(os.environ.get('CARGO_TARGET_DIR', 'target'), 'debug', 'uno-ld')
    lld = os.path.expanduser('~/llvm-project/build-lld/bin/ld.lld')
    keep = None
    while a and a[0] != '--':
        k = a.pop(0)
        if k == '--uno': uno = a.pop(0)
        elif k == '--lld': lld = a.pop(0)
        elif k == '--keep': keep = a.pop(0)
        else: sys.exit(f'不认识的选项 {k}')
    args = a[1:]
    d = keep or tempfile.mkdtemp()
    os.makedirs(d, exist_ok=True)
    outs = {}
    for who, exe in (('lld', lld), ('uno', uno)):
        out = os.path.join(d, who + '.out')
        r = subprocess.run([exe, *args, '-o', out], capture_output=True, text=True)
        if r.returncode:
            print(f'{who} 链接失败：{r.stderr.strip()}')
            return 1
        outs[who] = parse(out)
    (le, lp, ls), (ue, up, us) = outs['lld'], outs['uno']
    diff = []
    if le != ue:
        diff.append(f'入口 lld {le:#x} uno {ue:#x}')
    fmt = lambda p: f'{PT.get(p[0], hex(p[0]))} flags={p[1]} off={p[2]:#x} va={p[3]:#x} pa={p[4]:#x} filesz={p[5]:#x} memsz={p[6]:#x} align={p[7]:#x}'
    if lp != up:
        diff.append('程序头不同：\n  lld:\n' + '\n'.join('    ' + fmt(p) for p in lp) + '\n  uno:\n' + '\n'.join('    ' + fmt(p) for p in up))
    ln = {s[0]: s for s in ls}
    un = {s[0]: s for s in us}
    if [s[0] for s in ls] != [s[0] for s in us]:
        diff.append(f'节的次序不同：\n  lld {[s[0] for s in ls]}\n  uno {[s[0] for s in us]}')
    for n in ln.keys() | un.keys():
        if n not in ln or n not in un:
            diff.append(f'节 {n} 只在 {"lld" if n in ln else "uno"}')
            continue
        x, y = ln[n], un[n]
        f = lambda z: f'type={z[1]} flags={z[2]:#x} addr={z[3]:#x} size={z[4]:#x} align={z[5]:#x} entsize={z[6]:#x} offset={z[7]:#x}'
        if x[1:8] != y[1:8]:
            diff.append(f'节 {n}：lld {f(x)}；uno {f(y)}')
        elif x[8] != y[8]:
            k = next(i for i in range(min(len(x[8]), len(y[8]))) if x[8][i] != y[8][i])
            cnt = sum(1 for i in range(min(len(x[8]), len(y[8]))) if x[8][i] != y[8][i])
            diff.append(f'节 {n} 内容不同：{cnt} 字节，第一处 {x[3] + k:#x}：lld {x[8][k:k + 8].hex()} uno {y[8][k:k + 8].hex()}')
    if diff:
        print('\n'.join(diff))
        return 1
    print(f'相同（{len(ls)} 个分配地址的节、{len(lp)} 个程序头）')
    return 0


sys.exit(main())
