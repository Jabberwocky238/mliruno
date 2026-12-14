use super::*;

#[mlir::op(
    "rocdl.wmma.f32.16x16x16.bf8_fp8",
    format = "$a `,` $b `,` $c attr-dict `:` functional-type(operands, $res)",
    traits(LLVM_ScalarOrVectorOf<AnyInteger>(a), LLVM_ScalarOrVectorOf<AnyInteger>(b), LLVM_ScalarOrVectorOf<F32>(c), LLVM_ScalarOrVectorOf<F32>(res))
)]
pub struct WmmaF3216x16x16Bf8Fp8Op {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    pub res: Type<'static>,
}
