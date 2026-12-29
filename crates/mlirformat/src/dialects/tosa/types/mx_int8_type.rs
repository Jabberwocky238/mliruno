use crate::mlir;

/// MX 格式的 8 位整数
#[mlir::ty(
    "tosa.mxint8",
    format = ""
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MXInt8Type;
