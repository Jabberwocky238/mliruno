use crate::mlir;

/// `ptrdiff_t`
#[mlir::ty("emitc.ptrdiff_t")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PtrDiffTType;
