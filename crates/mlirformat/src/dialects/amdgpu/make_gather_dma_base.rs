use super::*;

/// Pair of based addresses used when moving tiles between LDS and global memory.
#[mlir::op(
    "amdgpu.make_gather_dma_base",
    format = "$global `[` $global_indices `]` `,` $lds `[` $lds_indices `]` attr-dict `:` type($global) `,` type($lds) `->` type(results)",
    traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct MakeGatherDmaBaseOp {
    pub global: ValueId,
    pub global_indices: Vec<ValueId>,
    pub lds: ValueId,
    pub lds_indices: Vec<ValueId>,
    pub base: Type<'static>,
}
