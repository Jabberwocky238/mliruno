use super::*;

/// 4D 分块矩阵乘（右操作数转置）
#[mlir::linalg_named(
    "linalg.mmt4d",
    memo = ["(d0, d1, d2, d3, d4, d5) -> (d0, d2, d3, d5)", "(d0, d1, d2, d3, d4, d5) -> (d1, d2, d4, d5)", "(d0, d1, d2, d3, d4, d5) -> (d0, d1, d3, d4)"],
    body = "add(arg2, mul(cast_signed(arg0, arg2), cast_signed(arg1, arg2)))"
)]
pub struct Mmt4D;
