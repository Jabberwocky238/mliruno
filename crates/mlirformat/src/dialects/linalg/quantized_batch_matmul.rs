use super::*;

/// 量化批量矩阵乘：先减零点再乘加
#[mlir::linalg_named(
    "linalg.quantized_batch_matmul",
    memo = ["(d0, d1, d2, d3) -> (d0, d1, d3)", "(d0, d1, d2, d3) -> (d0, d3, d2)", "(d0, d1, d2, d3) -> ()", "(d0, d1, d2, d3) -> ()", "(d0, d1, d2, d3) -> (d0, d1, d2)"],
    body = "add(arg4, mul(sub(cast_signed(arg0, arg4), cast_signed(arg2, arg4)), sub(cast_signed(arg1, arg4), cast_signed(arg3, arg4))))"
)]
pub struct QuantizedBatchMatmul;
