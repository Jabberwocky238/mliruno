use super::*;

/// MLIR wrapper for async global load to lds instructions
#[mlir::op(
    "amdgpu.global_load_async_to_lds",
    format = "$src `[` $srcIndices `]` `,` $dst `[` $dstIndices `]` (`,` $mask^)? attr-dict `:` $transferType `,` type($src) `,` type($dst)",
    traits(Index(src_indices, dst_indices), I1(mask), AttrSizedOperandSegments, GlobalLoadAsyncToLds(src, src_indices, dst, dst_indices, transfer_type), Reads(src), Writes(dst))
)]
pub struct GlobalLoadAsyncToLDSOp {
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
    #[dtype(is = i1)]
    pub mask: Option<ValueId>,
}
