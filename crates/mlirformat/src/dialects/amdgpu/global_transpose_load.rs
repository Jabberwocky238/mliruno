use super::*;

/// MLIR wrapper for global memory transpose load instructions
#[mlir::op(
    "amdgpu.global_transpose_load",
    format = "$src `[` $srcIndices `]` attr-dict `:` type($src) `->` type($result)",
    traits(Index(src_indices), AnyTypeOf<(FixedVectorOfLengthAndType<8, (I8, F8E5M2FNUZ, F8E4M3FNUZ, F8E5M2, F8E4M3FN, F16, BF16, I16)>, FixedVectorOfLengthAndType<16, (I<4>, F4E2M1FN, I<6>, F6E2M3FN, F6E3M2FN)>)>(result), SameVariadicOperandSize, GlobalTransposeLoad(src, src_indices, result), Reads(src))
)]
pub struct GlobalTransposeLoadOp {
    pub src: ValueId,
    #[name = "srcIndices"]
    #[dtype(is = index)]
    pub src_indices: Vec<ValueId>,
    pub result: Type<'static>,
}
