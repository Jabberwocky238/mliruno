use super::*;

#[mlir::op(
    "rocdl.swmmac.f32.16x16x32.bf16",
    format = "$a `,` $b `,` $c `,` $index attr-dict `:` functional-type(operands, $res)",
    traits(LLVM_VectorOf<AnyInteger>(a), LLVM_VectorOf<AnyInteger>(b), LLVM_VectorOf<F32>(c), I32(index), LLVM_VectorOf<F32>(res))
)]
pub struct SwmmacF3216x16x32Bf16Op {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    pub index: ValueId,
    pub res: Type<'static>,
}
