use super::*;

#[mlir::op(
    "memref.copy",
    format = "$source `,` $target attr-dict `:` type($source) `to` type($target)",
    traits(SameOperandsElementType, SameOperandsShape)
)]
pub struct CopyOp {
    pub source: ValueId,
    pub target: ValueId,
}
