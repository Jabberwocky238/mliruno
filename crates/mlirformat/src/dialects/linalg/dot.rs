use super::*;

/// 向量点积
#[mlir::linalg_named(
    "linalg.dot",
    memo = ["(d0) -> (d0)", "(d0) -> (d0)", "(d0) -> ()"],
    body = "add(arg2, mul(cast_signed(arg0, arg2), cast_signed(arg1, arg2)))"
)]
pub struct Dot;
