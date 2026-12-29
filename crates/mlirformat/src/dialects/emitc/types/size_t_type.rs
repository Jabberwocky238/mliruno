use crate::mlir;

/// `size_t`
#[mlir::ty("emitc.size_t")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SizeTType;
