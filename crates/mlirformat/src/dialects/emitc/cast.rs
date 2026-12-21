use super::*;

/// Cast operation
#[mlir::op(
    "emitc.cast",
    format = "$source attr-dict `:` type($source) `to` type($dest)"
)]
pub struct CastOp {
    pub source: ValueId,
    pub pure: bool,
    pub dest: Ty,
}
