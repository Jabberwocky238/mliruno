use super::*;

#[mlir::op(
    "rocdl.fdot2.f32.bf16",
    format = "$a `,` $b `,` $c attr-dict `:` functional-type(operands, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, FixedVectorOfLengthAndType<2, BF16>(a), FixedVectorOfLengthAndType<2, BF16>(b), F32(c), F32(res), I1Attr(clamp))
)]
pub struct Fdot2F32Bf16Op {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    #[attr(default = "false")]
    pub clamp: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
