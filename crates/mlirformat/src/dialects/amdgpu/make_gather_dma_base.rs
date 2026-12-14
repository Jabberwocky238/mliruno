use super::*;

/// Pair of based addresses used when moving tiles between LDS and global memory.
#[mlir::op(
    "amdgpu.make_gather_dma_base",
    format = "$global `[` $global_indices `]` `,` $lds `[` $lds_indices `]` attr-dict `:` type($global) `,` type($lds) `->` type(results)",
    traits(Index(global_indices, lds_indices), AnyTypeOf<AMDGPU_TDMGatherBaseType>(base), AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable, NoMemoryEffect, DmaBase(global, global_indices, lds, lds_indices))
)]
pub struct MakeGatherDmaBaseOp {
    pub global: ValueId,
    pub global_indices: Vec<ValueId>,
    pub lds: ValueId,
    pub lds_indices: Vec<ValueId>,
    pub base: Type<'static>,
}
