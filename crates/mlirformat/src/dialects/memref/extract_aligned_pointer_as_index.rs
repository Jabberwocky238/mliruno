use super::*;

#[mlir::op(
    "memref.extract_aligned_pointer_as_index",
    format = "$source `:` type($source) `->` qualified(type($aligned_pointer)) attr-dict",
    traits(Pure, AnyRankedOrUnrankedMemRef(source), Index(aligned_pointer))
)]
pub struct ExtractAlignedPointerAsIndexOp {
    pub source: ValueId,
    #[dtype(is = index)]
    pub aligned_pointer: Ty,
}

impl ExtractAlignedPointerAsIndexOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(|_, _| alloc::vec![Some("intptr".into())]);
}
