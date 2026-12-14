use super::*;

#[mlir::op(
    "rocdl.wmma.f32.16x16x16.f16",
    format = "$a `,` $b `,` $c attr-dict `:` functional-type(operands, $res)",
    traits(LLVM_ScalarOrVectorOf<F16>(a), LLVM_ScalarOrVectorOf<F16>(b), LLVM_ScalarOrVectorOf<F32>(c), LLVM_ScalarOrVectorOf<F32>(res))
)]
pub struct WmmaF3216x16x16F16Op {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    pub res: Type<'static>,
}
