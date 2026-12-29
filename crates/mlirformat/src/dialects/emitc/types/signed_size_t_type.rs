use crate::mlir;

/// `ssize_t`
#[mlir::ty("emitc.ssize_t")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SignedSizeTType;
