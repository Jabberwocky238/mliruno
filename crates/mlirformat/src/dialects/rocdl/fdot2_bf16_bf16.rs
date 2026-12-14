use super::*;

#[mlir::op(
    "rocdl.fdot2.bf16.bf16",
    format = "$a `,` $b `,` $c attr-dict `:` functional-type(operands, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, FixedVectorOfLengthAndType<2, BF16>(a), FixedVectorOfLengthAndType<2, BF16>(b), BF16(c), BF16(res))
)]
pub struct Fdot2Bf16Bf16Op {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    pub res: Type<'static>,
}
