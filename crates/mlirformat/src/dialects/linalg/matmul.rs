use super::*;

/// `C += A * B`（类型不同时按 `cast` 属性转换）
#[mlir::linalg_named(
    "linalg.matmul",
    maps = ["(d0, d1, d2) -> (d0, d2)", "(d0, d1, d2) -> (d2, d1)", "(d0, d1, d2) -> (d0, d1)"],
    body = "add(arg2, mul(cast(arg0, arg2), cast(arg1, arg2)))",
    attrs(cast),
    verify = MatmulMaps
)]
pub struct Matmul;
