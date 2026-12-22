#!/usr/bin/env python3
"""opt 与 mlir-opt 黑盒对比：同一输入、同一 pass，测墙钟时间与峰值内存。

用法：bench.py [--sizes 200x50,2000x50,10000x80] [--repeat 3]
输入由 gen.py 生成到临时目录；结果打印成表格。每次运行限时 300 秒。
"""
import argparse, os, re, subprocess, sys, tempfile, time

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
# 缺省用 dist 构建（cargo build --profile dist --bin uno-opt --all-features，带 LTO），没有就用 release
OPT = os.environ.get("OPT") or next((p for p in (os.path.join(ROOT, "target/dist/uno-opt"), os.path.join(ROOT, "target/release/uno-opt")) if os.path.exists(p)), "")
MLIR_OPT = os.path.expanduser("~/llvm-project/build-mlir/bin/mlir-opt")
GEN = os.path.join(ROOT, "scripts/bench/gen.py")

PASSES = {
    "parse+print": [],
    "canonicalize": ["--canonicalize"],
    "cse": ["--cse"],
    "canon,cse": ["--canonicalize", "--cse"],
    # 按 func.func 嵌套：两边都对各函数并行
    "f(canon)": ["--pass-pipeline=builtin.module(func.func(canonicalize))"],
    "f(cse)": ["--pass-pipeline=builtin.module(func.func(cse))"],
    "f(canon,cse)": ["--pass-pipeline=builtin.module(func.func(canonicalize,cse))"],
}


def run(cmd):
    """返回（秒，峰值 RSS MiB），失败返回 None"""
    t = time.perf_counter()
    p = subprocess.run(["/usr/bin/time", "-l", *cmd], stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, timeout=300)
    dt = time.perf_counter() - t
    if p.returncode:
        sys.stderr.write(f"失败：{' '.join(cmd)}\n{p.stderr.decode(errors='replace')[:300]}\n")
        return None
    m = re.search(rb"(\d+)\s+maximum resident set size", p.stderr)
    return dt, int(m.group(1)) / 2**20 if m else 0.0


def best(cmd, repeat):
    rs = [run(cmd) for _ in range(repeat)]
    if any(r is None for r in rs):
        return None
    return min(r[0] for r in rs), max(r[1] for r in rs)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--sizes", default="200x50,2000x50,10000x80")
    ap.add_argument("--repeat", type=int, default=3)
    a = ap.parse_args()
    tools = [
        ("uno-opt", [OPT]),
        ("uno-opt -1t", [OPT, "--mlir-disable-threading"]),
        ("mlir-opt", [MLIR_OPT]),
        ("mlir-opt -1t", [MLIR_OPT, "--mlir-disable-threading"]),
    ]
    with tempfile.TemporaryDirectory() as tmp:
        for size in a.sizes.split(","):
            n, k = size.split("x")
            path = os.path.join(tmp, f"{size}.mlir")
            with open(path, "w") as f:
                subprocess.run([sys.executable, GEN, n, k], stdout=f, check=True)
            mb = os.path.getsize(path) / 2**20
            print(f"\n## 输入 {size}（{n} 个函数 × {k} op，{mb:.1f} MiB）")
            print(f"{'pass':<14}" + "".join(f"{t:>22}" for t, _ in tools) + f"{'加速(多线程)':>14}")
            for pname, pargs in PASSES.items():
                row, res = f"{pname:<14}", {}
                for tname, cmd in tools:
                    r = best([*cmd, *pargs, path], a.repeat)
                    res[tname] = r
                    row += f"{'失败':>22}" if r is None else f"{r[0]:>10.3f}s {r[1]:>7.0f}MiB"
                if res["uno-opt"] and res["mlir-opt"]:
                    row += f"{res['mlir-opt'][0] / res['uno-opt'][0]:>13.2f}x"
                print(row, flush=True)


main()
