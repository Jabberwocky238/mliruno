use super::*;

#[mlir::op(
    "rocdl.swmmac.bf16.16x16x32.bf16",
    format = "$a `,` $b `,` $c `,` $index attr-dict `:` functional-type(operands, $res)",
    traits(LLVM_VectorOf<AnyInteger>(a), LLVM_VectorOf<AnyInteger>(b), LLVM_VectorOf<AnyInteger>(c), I32(index), LLVM_VectorOf<AnyInteger>(res))
)]
pub struct SwmmacBf1616x16x32Bf16Op {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    pub index: ValueId,
    pub res: Type<'static>,
}
