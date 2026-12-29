use crate::mlir;

/// `gpu.shuffle` 的方式
#[mlir::attr(
    "gpu.shuffle_mode",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum ShuffleMode {
    xor,
    down,
    up,
    idx,
}
