#!/usr/bin/env python3
"""上游 MLIR 测试的 RUN 行对照：把 mlir-opt 换成 uno-opt 跑 ~/llvm-project/mlir/test 里的 .mlir，用 FileCheck 判定。

简易 lit：只认 mlir-opt / FileCheck / not / count / split-file / cat / echo 组成的 RUN 行；
有别的工具（mlir-translate、mlir-runner ..）或未知替换（%{..}、%mlir_lib_dir ..）的文件记为 skip。

用法：
  upstream_run.py --opt PATH [--dirs Dialect/SCF ...] [--jobs N] [--out result.json] [--files-from LIST]
  --opt 取上游的 mlir-opt 时可以先校验脚本本身（应几乎全过）。
"""

import argparse
import concurrent.futures as cf
import json
import os
import re
import shlex
import subprocess
import sys
import tempfile

LLVM = os.path.expanduser("~/llvm-project")
TEST = os.path.join(LLVM, "mlir/test")
BIN = os.path.join(LLVM, "build-mlir/bin")
TOOLS = {"mlir-opt", "FileCheck", "not", "count", "split-file", "cat", "echo", "diff", "true", "false", "rm", "mkdir", "cp", "grep"}

# 只跑我们有的方言所在的目录（transform / tosa 等暂不做）
DEFAULT_DIRS = [
    "Dialect/Affine", "Dialect/Arith", "Dialect/Bufferization", "Dialect/Builtin", "Dialect/ControlFlow",
    "Dialect/Complex", "Dialect/Func", "Dialect/GPU", "Dialect/Index", "Dialect/Linalg", "Dialect/LLVMIR",
    "Dialect/Math", "Dialect/MemRef", "Dialect/SCF", "Dialect/SparseTensor", "Dialect/Tensor", "Dialect/UB",
    "Dialect/Vector", "Transforms", "IR",
    "Conversion/AffineToStandard", "Conversion/ArithToLLVM", "Conversion/ControlFlowToLLVM", "Conversion/FuncToLLVM",
    "Conversion/IndexToLLVM", "Conversion/MathToLibm", "Conversion/MathToLLVM", "Conversion/MemRefToLLVM",
    "Conversion/SCFToControlFlow", "Conversion/UBToLLVM", "Conversion/ReconcileUnrealizedCasts",
    "Conversion/VectorToLLVM", "Conversion/VectorToSCF", "Conversion/ComplexToLLVM", "Conversion/ConvertToLLVM",
]


def run_lines(text):
    """RUN 行（续行拼好）；有 REQUIRES / UNSUPPORTED 的返回 None"""
    if re.search(r"//\s*(REQUIRES|UNSUPPORTED|XFAIL):", text):
        return None
    runs, cur = [], ""
    for line in text.splitlines():
        m = re.match(r"\s*//\s*RUN:(.*)", line)
        if not m:
            continue
        s = m.group(1).rstrip()
        if s.endswith("\\"):
            cur += s[:-1] + " "
            continue
        runs.append(cur + s)
        cur = ""
    return runs


def substitute(cmd, path, tmp, opt):
    if re.search(r"%\{|%[a-z_]{3,}", cmd):
        return None
    d = os.path.dirname(path)
    cmd = cmd.replace("%s", path).replace("%S", d).replace("%p", d).replace("%t", os.path.join(tmp, "t"))
    out = []
    for seg in re.split(r"(\|\||&&|\||;)", cmd):
        if seg in ("|", "||", "&&", ";"):
            out.append(seg)
            continue
        words = seg.split()
        if not words:
            out.append(seg)
            continue
        # 段里的工具：跳过前面的 `not` / `not --crash` 和环境变量赋值
        ws = [w for w in words if not re.match(r"^[A-Z_]+=", w)]
        i = 0
        while i < len(ws) and ws[i] in ("not", "--crash"):
            i += 1
        tool = ws[i] if i < len(ws) else "not"
        if tool not in TOOLS:
            return None
        seg = re.sub(r"(?<![\w/-])mlir-opt(?![\w-])", opt, seg)
        for t in ("FileCheck", "not", "count", "split-file"):
            seg = re.sub(r"(?<![\w/-])%s(?![\w-])" % re.escape(t), os.path.join(BIN, t), seg)
        out.append(seg)
    return "".join(out)


def run_file(path, opt, timeout):
    rel = os.path.relpath(path, TEST)
    text = open(path, errors="ignore").read()
    runs = run_lines(text)
    if not runs:
        return rel, "skip", "无 RUN 或带 REQUIRES"
    if not any("mlir-opt" in r for r in runs):
        return rel, "skip", "不用 mlir-opt"
    with tempfile.TemporaryDirectory() as tmp:
        cmds = []
        for r in runs:
            c = substitute(r, path, tmp, opt)
            if c is None:
                return rel, "skip", "用到别的工具或替换：" + r.strip()[:120]
            cmds.append(c)
        for c in cmds:
            try:
                p = subprocess.run(["bash", "-o", "pipefail", "-c", c], cwd=tmp, capture_output=True, text=True, timeout=timeout)
            except subprocess.TimeoutExpired:
                return rel, "fail", "timeout: " + c[:200]
            if p.returncode != 0:
                return rel, "fail", (p.stderr or p.stdout)[-2000:]
    return rel, "pass", ""


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--opt", required=True)
    ap.add_argument("--dirs", nargs="*", default=DEFAULT_DIRS)
    ap.add_argument("--files-from")
    ap.add_argument("--jobs", type=int, default=os.cpu_count())
    ap.add_argument("--timeout", type=int, default=60)
    ap.add_argument("--out")
    a = ap.parse_args()
    opt = os.path.abspath(os.path.expanduser(a.opt))
    if a.files_from:
        files = [os.path.join(TEST, l.strip()) for l in open(a.files_from) if l.strip()]
    else:
        files = []
        for d in a.dirs:
            for root, _, fs in os.walk(os.path.join(TEST, d)):
                files += [os.path.join(root, f) for f in fs if f.endswith(".mlir")]
        files.sort()
    res = {}
    with cf.ThreadPoolExecutor(a.jobs) as ex:
        for rel, st, why in ex.map(lambda f: run_file(f, opt, a.timeout), files):
            res[rel] = (st, why)
    count = {k: sum(1 for s, _ in res.values() if s == k) for k in ("pass", "fail", "skip")}
    print(f"pass {count['pass']}  fail {count['fail']}  skip {count['skip']}  (total {len(res)})")
    if a.out:
        json.dump(res, open(a.out, "w"), ensure_ascii=False, indent=1)


if __name__ == "__main__":
    main()
