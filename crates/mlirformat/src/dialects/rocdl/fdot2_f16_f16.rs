use super::*;

#[mlir::op(
    "rocdl.fdot2.f16.f16",
    format = "$a `,` $b `,` $c attr-dict `:` functional-type(operands, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, FixedVectorOfLengthAndType<2, F16>(a), FixedVectorOfLengthAndType<2, F16>(b), F16(c), F16(res))
)]
pub struct Fdot2F16F16Op {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    pub res: Type<'static>,
}
