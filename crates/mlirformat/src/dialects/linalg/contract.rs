use super::*;

/// 一般的张量缩并：`indexing_maps` 必须写出（没有缺省值），函数体同 matmul（类型不同时按 `cast` 属性转换）
#[mlir::linalg_named(
    "linalg.contract",
    maps_required,
    body = "add(arg2, mul(cast(arg0, arg2), cast(arg1, arg2)))",
    attrs(cast)
)]
pub struct Contract;
