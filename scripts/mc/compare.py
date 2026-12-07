#!/usr/bin/env python3
"""mc 与 llvm-mc 黑盒对比：汇编方向（同一条指令，比较编码与打印回的汇编）与反汇编方向（同一编码，比较反汇编出的汇编）。

语料：llvm 源码树 llvm/test/MC/<Arch>/*.s 里的语句（去掉注释、标签、伪指令），按各文件 RUN 行的 -triple / -mattr 跑。
llvm-mc 读不进的语句不计；其余每条分为：
  match       编码相同（llvm 的 fixup 位不比），汇编文字也相同（空白、大小写归一）
  enc-only    编码相同，汇编文字不同（多为别名 / 写法）
  uncompressed llvm-mc 压成 16 位、mc 编成 32 位（缺压缩扩展）
  mismatch    编码不同
  unsupported mc 读不进
反汇编方向：取 llvm-mc 汇编出的、不含 fixup 的编码，两边各自 --disassemble，按编码对齐，分 match / text-diff / unsupported。
x86 的语料是 AT&T 语法，先经 llvm-mc 转成 Intel 写法（mc 的 x86 方言是 Intel 语法），再喂给双方。

用法：compare.py [--arch aarch64,riscv,x86] [--files 通配] [--out 目录] [--jobs N]
结果：各架构一张表 + 读不进最多的助记符；明细写到 --out（缺省 target/mc-compare/）。
"""
import argparse, collections, concurrent.futures as cf, glob, json, os, re, shlex, subprocess, sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
MC = os.environ.get("MC", os.path.join(ROOT, "target/release/uno-mc"))
LLVM = os.path.expanduser("~/llvm-project")
LLVM_MC = os.path.join(LLVM, "build/bin/llvm-mc")
ARCHES = {"aarch64": "AArch64", "riscv": "RISCV", "x86": "X86"}
MARK = "__mcmp"


def run_line(path):
    """文件的第一条 llvm-mc -show-encoding RUN 行：（triple，mattr 列表），没有为 None"""
    text = open(path, errors="replace").read()
    runs, cur = [], ""
    for l in text.splitlines():
        m = re.match(r"\s*(?:#|//|;|@)\s*RUN:(.*)", l)
        if not m:
            if cur:
                runs.append(cur); cur = ""
            continue
        part = m.group(1).strip()
        cur += " " + part.rstrip("\\")
        if not part.endswith("\\"):
            runs.append(cur); cur = ""
    for r in runs:
        r = r.split("|")[0]
        if "llvm-mc" not in r or "-show-encoding" not in r or "filetype=obj" in r or "-disassemble" in r:
            continue
        try:
            args = shlex.split(r.replace("%s", ""))
        except ValueError:
            continue
        triple, mattr = None, []
        for i, a in enumerate(args):
            if a.startswith("-triple=") or a.startswith("--triple="):
                triple = a.split("=", 1)[1]
            elif a in ("-triple", "--triple") and i + 1 < len(args):
                triple = args[i + 1]
            elif a.startswith("-mattr=") or a.startswith("--mattr="):
                mattr += [x for x in a.split("=", 1)[1].split(",") if x]
            elif a in ("-mattr", "--mattr") and i + 1 < len(args):
                mattr += [x for x in args[i + 1].split(",") if x]
        if triple:
            return triple, mattr
    return None


def statements(path, arch):
    """文件里的指令语句（去注释、标签、伪指令；只要单行单语句）"""
    out = []
    for l in open(path, errors="replace"):
        s = l
        for c in ("//", "#", ";") if arch != "x86" else ("//", "#"):
            if arch == "x86" and c == "#":
                # x86 AT&T 里 `#` 是注释
                pass
            i = s.find(c)
            if i >= 0:
                s = s[:i]
        s = s.strip()
        if not s or s.startswith(".") or s.endswith(":") or "{" in s and arch != "x86" or "%" in s and arch == "riscv":
            continue
        if re.match(r"^[\w.$]+:\s*\S", s):
            s = s.split(":", 1)[1].strip()
        out.append(s)
    return out


def parse_out(text):
    """mc / llvm-mc -show-encoding 的输出 → {组号: [(汇编, 字节[(值, 掩码)] | None)]}"""
    groups, cur = {}, None
    for l in text.splitlines():
        m = re.match(rf"\s*{MARK}(\d+):", l)
        if m:
            cur = int(m.group(1)); groups[cur] = []; continue
        if cur is None:
            continue
        m = re.search(r"(?://|#|;)\s*encoding:\s*\[(.*?)\]", l)
        if m:
            asm = l[: m.start()].strip()
            enc = []
            for t in m.group(1).split(","):
                t = t.strip()
                if t == "A":
                    enc.append((0, 0))
                elif t.startswith("0b"):
                    bits = t[2:]
                    v = int("".join("0" if c == "A" else c for c in bits), 2)
                    mask = int("".join("0" if c == "A" else "1" for c in bits), 2)
                    enc.append((v, mask))
                else:
                    try:
                        enc.append((int(t, 16), 0xFF))
                    except ValueError:
                        # 如 `0x90'A'`：含 fixup 的字节，不比
                        enc.append((0, 0))
            groups[cur].append((asm, enc))
        elif "fixup" in l:
            continue
        elif l.strip() and not l.strip().startswith("."):
            groups[cur].append((l.strip(), None))
    return groups


def parse_dis(text):
    """`--disassemble --show-encoding` 的输出 → {编码(字节元组): 汇编}"""
    out = {}
    for l in text.splitlines():
        m = re.search(r"(?://|#|;)\s*encoding:\s*\[(.*?)\]", l)
        if not m:
            continue
        try:
            key = tuple(int(t.strip(), 16) for t in m.group(1).split(","))
        except ValueError:
            continue
        out.setdefault(key, l[: m.start()].strip())
    return out


def disasm_rows(path, arch, triple, mattr, encs):
    """反汇编方向：llvm-mc 汇编出的（无 fixup 的）编码，两边各自反汇编后比汇编文字"""
    encs = sorted(set(encs))
    if not encs:
        return []
    src = "".join(" ".join(f"0x{b:02x}" for b in e) + "\n" for e in encs)
    margs = [f"-mattr={','.join(mattr)}"] if mattr else []
    ref = parse_dis(run([LLVM_MC, "--disassemble", "-show-encoding", f"-triple={triple}", *margs, *(["--output-asm-variant=1"] if arch == "x86" else [])], src))
    mine = parse_dis(run([MC, "--disassemble", "--show-encoding", f"--triple={triple}", *(["-" + a for a in margs])], src))
    rows = []
    for e in encs:
        if e not in ref:
            continue
        want, got = ref[e], mine.get(e)
        st = "unsupported" if got is None else ("match" if norm(want) == norm(got) else "text-diff")
        rows.append({"file": os.path.relpath(path, LLVM), "enc": [hex(b) for b in e], "status": st, "llvm": want, "mc": got or ""})
    return rows


def norm(asm):
    a = asm.lower().replace("\t", " ")
    a = re.sub(r"\s+", " ", a).strip()
    a = re.sub(r"\s*,\s*", ", ", a)
    a = re.sub(r"\s*([\[\]{}()])\s*", r"\1", a)
    return a


def enc_eq(want, got):
    if got is None or len(want) != len(got):
        return False
    return all((g[0] & w[1]) == (w[0] & w[1]) for w, g in zip(want, got))


def run(cmd, src):
    p = subprocess.run(cmd, input=src, capture_output=True, text=True, timeout=300)
    return p.stdout


def one_file(path, arch, tmp):
    rl = run_line(path)
    if not rl:
        return None, None
    triple, mattr = rl
    stmts = statements(path, arch)
    if not stmts:
        return None, None
    marked = "".join(f"{MARK}{i}:\n{s}\n" for i, s in enumerate(stmts))
    margs = [f"-mattr={','.join(mattr)}"] if mattr else []
    ref = parse_out(run([LLVM_MC, f"-triple={triple}", *margs, "-show-encoding", *(["--output-asm-variant=1"] if arch == "x86" else [])], marked))
    # 只留 llvm-mc 编成一条指令的
    keep = {i: g[0] for i, g in ref.items() if len(g) == 1 and g[0][1] is not None}
    if not keep:
        return None, None
    feed = [(i, stmts[i] if arch != "x86" else keep[i][0]) for i in sorted(keep)]
    if arch == "x86":
        # Intel 写法重新过一遍 llvm-mc 当参考（输入输出都是 Intel）
        src = "".join(f"{MARK}{i}:\n{s}\n" for i, s in feed)
        ref2 = parse_out(run([LLVM_MC, f"-triple={triple}", *margs, "-show-encoding", "-x86-asm-syntax=intel", "--output-asm-variant=1"], src))
        keep = {i: g[0] for i, g in ref2.items() if len(g) == 1 and g[0][1] is not None}
        feed = [(i, s) for i, s in feed if i in keep]
    src = "".join(f"{MARK}{i}:\n{s}\n" for i, s in feed)
    mine = parse_out(run([MC, f"--triple={triple}", *(["-" + a for a in margs]), "--show-encoding"], src))
    rows = []
    for i, s in feed:
        want_asm, want_enc = keep[i]
        got = mine.get(i) or []
        if not got:
            st = "unsupported"; got_asm, got_enc = "", None
        else:
            got_asm, got_enc = (got[0] if len(got) == 1 else ("; ".join(a for a, _ in got), None))
            if not enc_eq(want_enc, got_enc):
                # llvm-mc 压成了 16 位、mc 没压（缺对应的压缩扩展）
                st = "uncompressed" if len(want_enc) == 2 and got_enc is not None and len(got_enc) == 4 else "mismatch"
            elif norm(want_asm) == norm(got_asm):
                st = "match"
            else:
                st = "enc-only"
        rows.append({"file": os.path.relpath(path, LLVM), "stmt": s, "status": st, "llvm": want_asm, "mc": got_asm,
                     "llvm_enc": [hex(v) for v, _ in want_enc], "mc_enc": [hex(v) for v, _ in (got_enc or [])]})
    encs = [tuple(v for v, _ in enc) for _, enc in keep.values() if all(m == 0xFF for _, m in enc)]
    return rows, disasm_rows(path, arch, triple, mattr, encs)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--arch", default="aarch64,riscv,x86")
    ap.add_argument("--files", default="*.s")
    ap.add_argument("--out", default=os.path.join(ROOT, "target/mc-compare"))
    ap.add_argument("--jobs", type=int, default=os.cpu_count())
    a = ap.parse_args()
    os.makedirs(a.out, exist_ok=True)
    for arch in a.arch.split(","):
        files = sorted(glob.glob(os.path.join(LLVM, "llvm/test/MC", ARCHES[arch], a.files)))
        rows, drows = [], []
        with cf.ThreadPoolExecutor(a.jobs) as ex:
            for r, d in ex.map(lambda f: one_file(f, arch, a.out), files):
                rows += r or []
                drows += d or []
        # 同一语句在多个文件里出现时只计一次
        seen, uniq = set(), []
        for r in rows:
            k = (r["stmt"], r["llvm"])
            if k not in seen:
                seen.add(k); uniq.append(r)
        c = collections.Counter(r["status"] for r in uniq)
        total = len(uniq)
        enc_ok = c["match"] + c["enc-only"]
        print(f"\n## {arch}：{total} 条（{len(files)} 个文件）")
        for k in ("match", "enc-only", "uncompressed", "mismatch", "unsupported"):
            print(f"  {k:<12}{c[k]:>7}  {100 * c[k] / max(total, 1):6.2f}%")
        print(f"  编码正确率   {100 * enc_ok / max(total, 1):6.2f}%")
        miss = collections.Counter(r["stmt"].split()[0].lower() for r in uniq if r["status"] == "unsupported")
        print("  读不进最多的助记符：" + "，".join(f"{m}×{n}" for m, n in miss.most_common(25)))
        bad = collections.Counter(r["stmt"].split()[0].lower() for r in uniq if r["status"] == "mismatch")
        if bad:
            print("  编码不同的助记符：" + "，".join(f"{m}×{n}" for m, n in bad.most_common(25)))
        with open(os.path.join(a.out, f"{arch}.jsonl"), "w") as f:
            for r in uniq:
                f.write(json.dumps(r, ensure_ascii=False) + "\n")
        # 反汇编方向（同一编码只计一次）
        seen, duniq = set(), []
        for r in drows:
            k = tuple(r["enc"])
            if k not in seen:
                seen.add(k); duniq.append(r)
        c = collections.Counter(r["status"] for r in duniq)
        dt = len(duniq)
        print(f"  反汇编：{dt} 个编码")
        for k in ("match", "text-diff", "unsupported"):
            print(f"    {k:<12}{c[k]:>7}  {100 * c[k] / max(dt, 1):6.2f}%")
        miss = collections.Counter(r["llvm"].split()[0].lower() for r in duniq if r["status"] == "unsupported")
        print("    反汇编不出最多的助记符：" + "，".join(f"{m}×{n}" for m, n in miss.most_common(20)))
        with open(os.path.join(a.out, f"{arch}-disasm.jsonl"), "w") as f:
            for r in duniq:
                f.write(json.dumps(r, ensure_ascii=False) + "\n")


main()
