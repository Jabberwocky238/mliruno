use super::*;

#[mlir::op(
    "memref.extract_aligned_pointer_as_index",
    asm_name = "intptr",
    format = "$source `:` type($source) `->` qualified(type($aligned_pointer)) attr-dict",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyRankedOrUnrankedMemRef(source), Index(aligned_pointer))
)]
pub struct ExtractAlignedPointerAsIndexOp {
    pub source: ValueId,
    #[dtype(is = index)]
    pub aligned_pointer: Type<'static>,
}
