#!/usr/bin/env python3
"""从上游 custom 形式的 fixture 生成 mlir-opt 的 generic 形式（mlir-opt 自身的不动点）。

用法：scripts/fixtures/gen_generic.py <custom 目录> <输出目录> [mlir-opt 路径]
每个 `// -----` 块单独转换；mlir-opt 拒绝或不是不动点的块跳过，记入 <输出目录>/skipped.txt。
"""
import os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

src, out = Path(sys.argv[1]), Path(sys.argv[2])
opt = sys.argv[3] if len(sys.argv) > 3 else str(Path.home() / "llvm-project/build-mlir/bin/mlir-opt")
out.mkdir(parents=True, exist_ok=True)

def generic(text):
    r = subprocess.run([opt, "--mlir-print-op-generic", "-"], input=text, capture_output=True, text=True)
    return r.stdout if r.returncode == 0 else None

def one(path):
    chunks = path.read_text().split("\n// -----")
    kept, skipped = [], []
    for k, c in enumerate(chunks):
        c = c.lstrip("-")
        g = generic(c)
        if g is None:
            skipped.append((path.name, k, "rejected"))
            continue
        if generic(g) != g:
            skipped.append((path.name, k, "not-a-fixed-point"))
            continue
        kept.append(g.rstrip("\n") + "\n")
    if kept:
        (out / path.name).write_text("// -----\n".join(kept))
    return skipped

files = sorted(src.glob("*.mlir"))
with ThreadPoolExecutor(os.cpu_count() or 8) as ex:
    results = list(ex.map(one, files))
with open(out / "skipped.txt", "w") as f:
    for s in results:
        for name, k, why in s:
            f.write(f"{name}\t{k}\t{why}\n")
print(len(files), "files,", sum(map(len, results)), "chunks skipped")
