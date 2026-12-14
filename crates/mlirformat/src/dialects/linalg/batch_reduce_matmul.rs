use super::*;

/// 批量矩阵乘并沿批维求和
#[mlir::linalg_named(
    "linalg.batch_reduce_matmul",
    maps = ["(d0, d1, d2, d3) -> (d0, d1, d3)", "(d0, d1, d2, d3) -> (d0, d3, d2)", "(d0, d1, d2, d3) -> (d1, d2)"],
    body = "add(arg2, mul(cast_signed(arg0, arg2), cast_signed(arg1, arg2)))",
    attrs(cast),
    verify = BatchReduceMatmulMaps
)]
pub struct BatchReduceMatmul;
