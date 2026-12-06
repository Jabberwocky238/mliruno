use super::*;

/// 量化矩阵乘：先减零点再乘加
#[mlir::linalg_named(
    "linalg.quantized_matmul",
    memo = ["(d0, d1, d2) -> (d0, d2)", "(d0, d1, d2) -> (d2, d1)", "(d0, d1, d2) -> ()", "(d0, d1, d2) -> ()", "(d0, d1, d2) -> (d0, d1)"],
    body = "add(arg4, mul(sub(cast_signed(arg0, arg4), cast_signed(arg2, arg4)), sub(cast_signed(arg1, arg4), cast_signed(arg3, arg4))))"
)]
pub struct QuantizedMatmul;
