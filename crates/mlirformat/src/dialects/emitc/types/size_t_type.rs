use crate::mlir;

/// `size_t`
#[mlir::ty(
    "emitc.size_t",
    format = ""
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SizeTType;
