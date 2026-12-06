use super::*;

/// 矩阵乘向量
#[mlir::linalg_named(
    "linalg.matvec",
    memo = ["(d0, d1) -> (d0, d1)", "(d0, d1) -> (d1)", "(d0, d1) -> (d0)"],
    body = "add(arg2, mul(cast_signed(arg0, arg2), cast_signed(arg1, arg2)))"
)]
pub struct Matvec;
