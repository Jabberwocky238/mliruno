#!/usr/bin/env python3
"""unotest 运行器：读每个用例的元数据块，调用 uno-opt / uno-mc，按 CHECK 行或 negative 判定。格式见 README.md。

用法：
  run.py --bin DIR [路径 ...] [--features a,b] [--jobs N] [-v]
"""

import argparse
import concurrent.futures as cf
import os
import re
import shlex
import signal
import subprocess
import sys

ROOT = os.path.dirname(os.path.abspath(__file__))
TEST = os.path.join(ROOT, "test")
COMMENT = {".mlir": ("//",), ".s": ("#", "//"), ".S": ("#", "//")}  # 多个时按首个非空行选
TOOLS = ("uno-opt", "uno-mc")
FLAG_ARGS = {
    "roundtrip": ["--verify-roundtrip"],
    "generic": ["--mlir-print-op-generic"],
    "single-thread": ["--mlir-disable-threading"],
}
PHASES = ("parse", "pass", "emit")
CHECK_RE = re.compile(r"^(CHECK|CHECK-NEXT|CHECK-NOT):\s?(.*)$")


class MetaError(Exception):
    pass


def squash(s):
    return " ".join(s.split())


# ---------- 元数据：YAML 子集 ----------

def scalar(v):
    v = v.strip()
    if len(v) >= 2 and v[0] == v[-1] and v[0] in "\"'":
        return v[1:-1]
    if v.startswith("[") and v.endswith("]"):
        return [scalar(x) for x in v[1:-1].split(",") if x.strip()]
    return v


def parse_yaml(lines):
    """支持 `k: v`、`k: [a, b]`、`k: |` 多行块、以及一层缩进的子映射"""
    out, i = {}, 0
    while i < len(lines):
        line = lines[i]
        if not line.strip():
            i += 1
            continue
        if line[0] == " ":
            raise MetaError(f"元数据第 {i + 1} 行缩进不对：{line!r}")
        m = re.match(r"^([A-Za-z_][\w-]*):(.*)$", line)
        if not m:
            raise MetaError(f"元数据第 {i + 1} 行不是 `键: 值`：{line!r}")
        key, rest = m.group(1), m.group(2).strip()
        i += 1
        if key in out:
            raise MetaError(f"元数据键重复：{key}")
        if rest in ("|", ">"):
            block = []
            while i < len(lines) and (not lines[i].strip() or lines[i].startswith(" ")):
                block.append(lines[i].strip())
                i += 1
            out[key] = ("\n" if rest == "|" else " ").join(block).strip()
        elif rest:
            out[key] = scalar(rest)
        else:
            sub = {}
            while i < len(lines) and lines[i].startswith(" "):
                sm = re.match(r"^\s+([A-Za-z_][\w-]*):(.*)$", lines[i])
                if not sm:
                    raise MetaError(f"子映射 {key} 里的行不是 `键: 值`：{lines[i]!r}")
                sub[sm.group(1)] = scalar(sm.group(2))
                i += 1
            out[key] = sub
    return out


def read_case(path, features):
    ext = os.path.splitext(path)[1]
    prefixes = COMMENT.get(ext)
    if prefixes is None:
        raise MetaError(f"不认识的扩展名 {ext}")
    text = open(path, encoding="utf-8").read()
    first = next((l.lstrip() for l in text.splitlines() if l.strip()), "")
    prefix = next((p for p in prefixes if first.startswith(p)), None)
    if prefix is None:
        raise MetaError(f"首行应以注释 {' 或 '.join(prefixes)} 开头（元数据块）")
    body = []  # 去掉注释前缀后的行（只收注释行）
    for line in text.splitlines():
        s = line.lstrip()
        if s.startswith(prefix):
            s = s[len(prefix):]
            body.append(s[1:] if s.startswith(" ") else s)
        else:
            body.append(None)
    # 元数据块：第一个 `---` 到下一个 `---`
    try:
        start = next(i for i, s in enumerate(body) if s is not None and s.strip() == "---")
        end = next(i for i in range(start + 1, len(body)) if body[i] is not None and body[i].strip() == "---")
    except StopIteration:
        raise MetaError("没有 `---` 包起来的元数据块")
    meta_lines = []
    for s in body[start + 1:end]:
        if s is None:
            raise MetaError("元数据块里混进了非注释行")
        meta_lines.append(s)
    meta = parse_yaml(meta_lines)

    known = {"description", "info", "spec", "features", "flags", "tool", "args", "negative"}
    unknown = set(meta) - known
    if unknown:
        raise MetaError(f"未知的元数据键：{', '.join(sorted(unknown))}")
    if not meta.get("description"):
        raise MetaError("缺 description")
    feats = meta.get("features")
    if not isinstance(feats, list) or not feats:
        raise MetaError("缺 features（列表）")
    bad = [f for f in feats if f not in features]
    if bad:
        raise MetaError(f"features 不在 features.txt 里：{', '.join(bad)}")
    flags = meta.get("flags", [])
    if not isinstance(flags, list):
        raise MetaError("flags 要写成列表")
    bad = [f for f in flags if f not in FLAG_ARGS]
    if bad:
        raise MetaError(f"未知的 flag：{', '.join(bad)}")
    tool = meta.get("tool", "uno-opt")
    if tool not in TOOLS:
        raise MetaError(f"未知的 tool：{tool}")
    if tool != "uno-opt" and flags:
        raise MetaError("flags 只用于 uno-opt")
    neg = meta.get("negative")
    if neg is not None:
        if not isinstance(neg, dict) or neg.get("phase") not in PHASES or not neg.get("message"):
            raise MetaError(f"negative 要有 phase（{'/'.join(PHASES)}）与 message")

    checks = []
    for i, s in enumerate(body):
        if s is None or start <= i <= end:
            continue
        m = CHECK_RE.match(s.strip())
        if m:
            checks.append((m.group(1), squash(m.group(2)), i + 1))
    if neg is not None and checks:
        raise MetaError("negative 用例不写 CHECK 行")
    if checks and checks[0][0] == "CHECK-NEXT":
        raise MetaError("第一条检查不能是 CHECK-NEXT")
    return meta, checks


# ---------- 判定 ----------

def match_checks(output, checks):
    """返回 None 表示通过，否则是原因"""
    lines = [squash(l) for l in output.splitlines()]
    pos = -1          # 上一个匹配所在行
    pending_not = []  # 等下一个正向匹配来界定范围的 CHECK-NOT
    for kind, pat, lineno in checks:
        if kind == "CHECK-NOT":
            pending_not.append((pat, lineno))
            continue
        if kind == "CHECK-NEXT":
            nxt = pos + 1
            if nxt >= len(lines) or pat not in lines[nxt]:
                got = lines[nxt] if nxt < len(lines) else "<输出结束>"
                return f"第 {lineno} 行 CHECK-NEXT 没对上：要 {pat!r}，下一行是 {got!r}"
            found = nxt
        else:
            found = next((j for j in range(pos + 1, len(lines)) if pat in lines[j]), None)
            if found is None:
                return f"第 {lineno} 行 CHECK 找不到：{pat!r}"
        for npat, nline in pending_not:
            for j in range(pos + 1, found):
                if npat in lines[j]:
                    return f"第 {nline} 行 CHECK-NOT 出现了：{npat!r}（输出第 {j + 1} 行）"
        pending_not = []
        pos = found
    for npat, nline in pending_not:
        for j in range(pos + 1, len(lines)):
            if npat in lines[j]:
                return f"第 {nline} 行 CHECK-NOT 出现了：{npat!r}（输出第 {j + 1} 行）"
    return None


def crashed(proc):
    if proc.returncode < 0:
        return f"被信号 {signal.Signals(-proc.returncode).name} 杀掉"
    if "panicked at" in proc.stderr:
        return "panic"
    return None


def run_case(path, bindir, features, timeout):
    try:
        meta, checks = read_case(path, features)
    except (MetaError, UnicodeDecodeError) as e:
        return "meta", str(e), None
    tool = meta.get("tool", "uno-opt")
    args = shlex.split(meta.get("args", "%s"))
    args = [a.replace("%s", path) for a in args]
    for f in meta.get("flags", []):
        args += FLAG_ARGS[f]
    cmd = [os.path.join(bindir, tool)] + args
    try:
        proc = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout)
    except subprocess.TimeoutExpired:
        return "fail", f"超时（{timeout} 秒）", (cmd, "", "")
    detail = (cmd, proc.stdout, proc.stderr)
    c = crashed(proc)
    if c:
        return "fail", f"工具崩溃：{c}", detail
    neg = meta.get("negative")
    if neg is not None:
        if proc.returncode == 0:
            return "fail", "预期失败，实际成功", detail
        if squash(neg["message"]) not in squash(proc.stderr):
            return "fail", f"报错里没有 {neg['message']!r}", detail
        return "pass", None, detail
    if proc.returncode != 0:
        return "fail", f"退出码 {proc.returncode}", detail
    why = match_checks(proc.stdout, checks)
    if why:
        return "fail", why, detail
    return "pass", None, detail


# ---------- 入口 ----------

def collect(paths):
    out = []
    for p in paths:
        p = os.path.abspath(p if os.path.exists(p) else os.path.join(ROOT, p))
        if os.path.isfile(p):
            out.append(p)
            continue
        if not os.path.isdir(p):
            sys.exit(f"找不到：{p}")
        for d, _, files in os.walk(p):
            out += [os.path.join(d, f) for f in files if os.path.splitext(f)[1] in COMMENT]
    return sorted(set(out))


def load_features():
    feats = set()
    for line in open(os.path.join(ROOT, "features.txt"), encoding="utf-8"):
        line = line.split("#", 1)[0].strip()
        if line:
            feats.add(line)
    return feats


def main():
    ap = argparse.ArgumentParser(description="unotest 运行器")
    ap.add_argument("paths", nargs="*", default=[TEST], help="用例文件或目录（缺省 test/）")
    ap.add_argument("--bin", required=True, help="uno-opt / uno-mc 所在目录")
    ap.add_argument("--features", default="", help="只跑 features 含其中任一项的用例，逗号分隔")
    ap.add_argument("--jobs", type=int, default=os.cpu_count() or 4)
    ap.add_argument("--timeout", type=int, default=60)
    ap.add_argument("-v", "--verbose", action="store_true")
    a = ap.parse_args()

    for t in TOOLS:
        if not os.path.exists(os.path.join(a.bin, t)):
            print(f"注意：{a.bin} 下没有 {t}，用到它的用例会失败", file=sys.stderr)
    features = load_features()
    want = {f for f in a.features.split(",") if f}
    cases = collect(a.paths)
    if want:
        kept = []
        for c in cases:
            try:
                meta, _ = read_case(c, features)
            except (MetaError, UnicodeDecodeError):
                kept.append(c)  # 元数据坏的照样报出来
                continue
            if want & set(meta["features"]):
                kept.append(c)
        cases = kept

    results = {}
    with cf.ThreadPoolExecutor(a.jobs) as ex:
        futs = {ex.submit(run_case, c, a.bin, features, a.timeout): c for c in cases}
        for f in cf.as_completed(futs):
            results[futs[f]] = f.result()

    counts = {"pass": 0, "fail": 0, "meta": 0}
    for c in cases:
        status, why, detail = results[c]
        counts[status] += 1
        if status == "pass":
            continue
        rel = os.path.relpath(c, ROOT)
        print(f"{'FAIL' if status == 'fail' else 'META'} {rel}: {why}")
        if a.verbose and detail:
            cmd, out, err = detail
            print("  命令：" + " ".join(shlex.quote(x) for x in cmd))
            for name, s in (("stdout", out), ("stderr", err)):
                if s.strip():
                    print(f"  {name}：")
                    print("    " + s.rstrip().replace("\n", "\n    "))
    print(f"\n共 {len(cases)}：通过 {counts['pass']}，失败 {counts['fail']}，元数据错误 {counts['meta']}")
    sys.exit(0 if counts["pass"] == len(cases) else 1)


if __name__ == "__main__":
    main()
