use super::*;

/// 批量向量乘矩阵
#[mlir::linalg_named(
    "linalg.batch_vecmat",
    memo = ["(d0, d1, d2) -> (d0, d2)", "(d0, d1, d2) -> (d0, d2, d1)", "(d0, d1, d2) -> (d0, d1)"],
    body = "add(arg2, mul(cast_signed(arg0, arg2), cast_signed(arg1, arg2)))"
)]
pub struct BatchVecmat;
