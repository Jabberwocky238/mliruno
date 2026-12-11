use super::*;

/// MLIR wrapper for CDNA transpose Load instructions
#[mlir::op(
    "amdgpu.transpose_load",
    format = "$src `[` $srcIndices `]` attr-dict `:` type($src) `->` type($result)",
    traits(SameVariadicOperandSize)
)]
pub struct TransposeLoadOp {
    pub src: ValueId,
    #[name = "srcIndices"]
    #[dtype(is = index)]
    pub src_indices: Vec<ValueId>,
    pub result: Type<'static>,
}
