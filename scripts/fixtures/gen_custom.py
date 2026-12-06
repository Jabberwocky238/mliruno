#!/usr/bin/env python3
"""从 generic fixture 生成 mlir-opt 的 custom 形式（mlir-opt 自身的不动点），块与 generic 一一对应。

用法：scripts/fixtures/gen_custom.py <generic 目录> <输出目录> [mlir-opt 路径]
custom 形式不是不动点的块写成空块（只有换行），并记入 <输出目录>/skipped.txt，以保持块序号对应。
"""
import os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

src, out = Path(sys.argv[1]), Path(sys.argv[2])
opt = sys.argv[3] if len(sys.argv) > 3 else str(Path.home() / "llvm-project/build-mlir/bin/mlir-opt")
out.mkdir(parents=True, exist_ok=True)

def custom(text):
    r = subprocess.run([opt, "-"], input=text, capture_output=True, text=True)
    return r.stdout if r.returncode == 0 else None

def one(path):
    chunks = path.read_text().split("// -----\n")
    kept, skipped = [], []
    for k, c in enumerate(chunks):
        g = custom(c)
        if g is None or custom(g) != g:
            skipped.append((path.name, k))
            kept.append("\n")
            continue
        kept.append(g)
    (out / path.name).write_text("// -----\n".join(kept))
    return skipped

files = sorted(src.glob("*.mlir"))
with ThreadPoolExecutor(os.cpu_count() or 8) as ex:
    results = list(ex.map(one, files))
with open(out / "skipped.txt", "w") as f:
    for s in results:
        for name, k in s:
            f.write(f"{name}\t{k}\n")
print(len(files), "files,", sum(map(len, results)), "chunks not a custom fixed point")
