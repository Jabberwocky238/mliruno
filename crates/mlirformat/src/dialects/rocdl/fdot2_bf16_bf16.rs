use super::*;

#[mlir::op(
    "rocdl.fdot2.bf16.bf16",
    format = "$a `,` $b `,` $c attr-dict `:` functional-type(operands, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct Fdot2Bf16Bf16Op {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    pub res: Type<'static>,
}
