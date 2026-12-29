use crate::mlir;

/// 维度
#[mlir::attr(
    "gpu.dim",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Dimension {
    x,
    y,
    z,
}
