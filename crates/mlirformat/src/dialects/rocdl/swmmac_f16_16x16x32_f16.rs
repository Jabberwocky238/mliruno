use super::*;

#[mlir::op(
    "rocdl.swmmac.f16.16x16x32.f16",
    format = "$a `,` $b `,` $c `,` $index attr-dict `:` functional-type(operands, $res)",
    traits(LLVM_VectorOf<F16>(a), LLVM_VectorOf<F16>(b), LLVM_VectorOf<F16>(c), I32(index), LLVM_VectorOf<F16>(res))
)]
pub struct SwmmacF1616x16x32F16Op {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    pub index: ValueId,
    pub res: Type<'static>,
}
