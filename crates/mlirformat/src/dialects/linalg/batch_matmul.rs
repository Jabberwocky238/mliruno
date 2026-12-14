use super::*;

/// 批量矩阵乘：`C[b] += A[b] * B[b]`
#[mlir::linalg_named(
    "linalg.batch_matmul",
    maps = ["(d0, d1, d2, d3) -> (d0, d1, d3)", "(d0, d1, d2, d3) -> (d0, d3, d2)", "(d0, d1, d2, d3) -> (d0, d1, d2)"],
    body = "add(arg2, mul(cast(arg0, arg2), cast(arg1, arg2)))",
    attrs(cast),
    verify = BatchMatmulMaps
)]
pub struct BatchMatmul;
