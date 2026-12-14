use super::*;

#[mlir::op(
    "memref.copy",
    format = "$source `,` $target attr-dict `:` type($source) `to` type($target)",
    traits(SameOperandsElementType, SameOperandsShape, Reads(source), Writes(target))
)]
pub struct CopyOp {
    pub source: ValueId,
    pub target: ValueId,
}
