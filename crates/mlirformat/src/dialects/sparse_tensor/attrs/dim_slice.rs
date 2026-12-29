
use crate::mlir;

/// 一维的切片 `#sparse_tensor<slice(1, 4, 1)>`（偏移、大小、步长）；`?` 是动态的
#[mlir::attr(
    "sparse_tensor.slice",
    format = "`(` dyn_int($offset) `,` dyn_int($size) `,` dyn_int($stride) `)`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DimSlice {
    pub offset: Option<i64>,
    pub size: Option<i64>,
    pub stride: Option<i64>,
}

impl Default for DimSlice {
    fn default() -> Self {
        Self { offset: Some(0), size: None, stride: Some(1) }
    }
}
