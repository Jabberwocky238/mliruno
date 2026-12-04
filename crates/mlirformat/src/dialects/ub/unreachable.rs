use super::*;

#[mlir::op("ub.unreachable", format = "attr-dict", traits(IsTerminator))]
pub struct UnreachableOp {}
