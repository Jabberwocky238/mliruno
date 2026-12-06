use super::*;

#[mlir::op(
    "memref.extract_aligned_pointer_as_index",
    asm_name = "intptr",
    format = "$source `:` type($source) `->` qualified(type($aligned_pointer)) attr-dict",
    results(aligned_pointer),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct ExtractAlignedPointerAsIndexOp {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'static>,
    #[dtype(is = index)]
    pub aligned_pointer: Type<'static>,
}
