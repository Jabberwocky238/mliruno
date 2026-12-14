use super::*;

/// MLIR wrapper for CDNA transpose Load instructions
#[mlir::op(
    "amdgpu.transpose_load",
    format = "$src `[` $srcIndices `]` attr-dict `:` type($src) `->` type($result)",
    traits(Index(src_indices), AnyVectorOfAnyRank(result), SameVariadicOperandSize, TransposeLoad(src, src_indices, result), Reads(src))
)]
pub struct TransposeLoadOp {
    pub src: ValueId,
    #[name = "srcIndices"]
    #[dtype(is = index)]
    pub src_indices: Vec<ValueId>,
    pub result: Type<'static>,
}
