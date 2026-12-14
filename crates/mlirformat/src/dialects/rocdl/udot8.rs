use super::*;

#[mlir::op(
    "rocdl.udot8",
    format = "$a `,` $b `,` $c attr-dict `:` functional-type(operands, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, I32(a), I32(b), I32(c), I32(res), I1Attr(clamp))
)]
pub struct Udot8Op {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    #[attr(default = "false")]
    pub clamp: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
