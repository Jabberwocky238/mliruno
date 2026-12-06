use super::*;

#[mlir::op(
    "memref.copy",
    format = "$source `,` $target attr-dict `:` type($source) `to` type($target)",
    traits(SameOperandsElementType, SameOperandsShape)
)]
pub struct CopyOp {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(target_ty)]
    pub target: ValueId,
    pub source_ty: Type<'static>,
    pub target_ty: Type<'static>,
}
