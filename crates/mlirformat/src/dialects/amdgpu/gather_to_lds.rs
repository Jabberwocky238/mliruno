use super::*;

/// MLIR wrapper for CDNA Gather to LDS instructions
#[mlir::op(
    "amdgpu.gather_to_lds",
    format = "(`async` $async^)? $src `[` $srcIndices `]` `,` $dst `[` $dstIndices `]` attr-dict `:` $transferType `,` type($src) `,` type($dst)",
    traits(AttrSizedOperandSegments)
)]
pub struct GatherToLDSOp {
    pub src: ValueId,
    #[name = "srcIndices"]
    #[dtype(is = index)]
    pub src_indices: Vec<ValueId>,
    pub dst: ValueId,
    #[name = "dstIndices"]
    #[dtype(is = index)]
    pub dst_indices: Vec<ValueId>,
    #[name = "transferType"]
    #[attr]
    pub transfer_type: Type<'static>,
    #[name = "async"]
    pub async_: bool,
}
