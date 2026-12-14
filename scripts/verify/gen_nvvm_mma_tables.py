#!/usr/bin/env python3
"""从上游 NVVMOps.td 的 `NVVM_MMA_OPS`（llvm-tblgen --dump-json，缓存同 gap.py）生成
crates/mlirformat/src/dialects/nvvm/mma_tables.rs：wmma.load / store / mma 支持的形状与元素类型（上游 getIntrinsicID 非 0 的组合）。

用法：scripts/verify/gen_nvvm_mma_tables.py（先跑过 gap.py 生成 JSON 缓存）
"""
import json, os

CACHE = os.path.join(os.environ.get("TMPDIR", "/tmp"), "mliruno-td", "mlir_Dialect_LLVMIR_NVVMOps.td.json")
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../crates/mlirformat/src/dialects/nvvm/mma_tables.rs")

j = json.load(open(CACHE))
ops = j["NVVM_MMA_OPS"]


def reg(x):
    r = j[x["def"]]
    return r["m"], r["n"], r["k"], r["frag"], r["ptx_elt_type"]


def ldst(name):
    rows = sorted({reg(x) for x in ops[name]})
    return "\n".join(f'    ({m}, {n}, {k}, "{f}", "{t}"),' for m, n, k, f, t in rows), len(rows)


ld, nld = ldst("all_ld_ops")
st, nst = ldst("all_st_ops")
mma = sorted({(reg(a)[:3], reg(a)[4], reg(c)[4]) for a, _b, c, _d in ops["all_wmma_ops"]})
mma_rows = "\n".join(f'    ({m}, {n}, {k}, "{a}", "{c}"),' for (m, n, k), a, c in mma)

open(OUT, "w").write(f"""//! 由 scripts/verify/gen_nvvm_mma_tables.py 从上游 NVVMOps.td 的 `NVVM_MMA_OPS` 生成，勿手改。
//! 上游 `WMMALoadOp` / `WMMAStoreOp` / `WMMAMmaOp::getIntrinsicID` 非 0 的组合（layout 两种都有）。

/// wmma.load：(m, n, k, frag, eltype)
pub(super) const WMMA_LOAD: [(i64, i64, i64, &str, &str); {nld}] = [
{ld}
];

/// wmma.store：(m, n, k, frag, eltype)
pub(super) const WMMA_STORE: [(i64, i64, i64, &str, &str); {nst}] = [
{st}
];

/// wmma.mma：(m, n, k, eltypeA, eltypeB)（eltypeB 是累加 / 结果的类型）
pub(super) const WMMA_MMA: [(i64, i64, i64, &str, &str); {len(mma)}] = [
{mma_rows}
];
""")
print(f"ld {nld}, st {nst}, mma {len(mma)}")
