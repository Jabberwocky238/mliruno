use super::*;

/// MLIR wrapper for global memory transpose load instructions
#[mlir::op(
    "amdgpu.global_transpose_load",
    format = "$src `[` $srcIndices `]` attr-dict `:` type($src) `->` type($result)",
    traits(SameVariadicOperandSize)
)]
pub struct GlobalTransposeLoadOp {
    pub src: ValueId,
    #[name = "srcIndices"]
    #[dtype(is = index)]
    pub src_indices: Vec<ValueId>,
    pub result: Type<'static>,
}
