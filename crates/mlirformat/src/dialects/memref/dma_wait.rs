use super::*;

#[mlir::op(
    "memref.dma_wait",
    format = "$tagMemRef `[` $tagIndices `]` `,` $numElements attr-dict `:` type($tagMemRef)",
    traits(DmaWaitIndices(tag_mem_ref, tag_indices))
)]
pub struct DmaWaitOp {
    #[name = "tagMemRef"]
    pub tag_mem_ref: ValueId,
    #[name = "tagIndices"]
    #[dtype(is = index)]
    pub tag_indices: Vec<ValueId>,
    #[name = "numElements"]
    #[dtype(is = index)]
    pub num_elements: ValueId,
}
