use super::*;

#[mlir::op(
    "memref.dma_wait",
    format = "$tagMemRef `[` $tagIndices `]` `,` $numElements attr-dict `:` type($tagMemRef)"
)]
pub struct DmaWaitOp {
    #[slot(tag_mem_ref_ty, name = "tagMemRef")]
    pub tag_mem_ref: ValueId,
    #[slot(tag_indices_ty, name = "tagIndices")]
    pub tag_indices: Vec<ValueId>,
    #[slot(num_elements_ty, name = "numElements")]
    pub num_elements: ValueId,
    pub tag_mem_ref_ty: Type<'static>,
    #[dtype(is = index)]
    pub tag_indices_ty: Type<'static>,
    #[dtype(is = index)]
    pub num_elements_ty: Type<'static>,
}
