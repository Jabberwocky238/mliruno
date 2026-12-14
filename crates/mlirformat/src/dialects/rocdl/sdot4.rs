use super::*;

#[mlir::op(
    "rocdl.sdot4",
    format = "$a `,` $b `,` $c attr-dict `:` functional-type(operands, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, I32(a), I32(b), I32(c), I32(res), I1Attr(clamp))
)]
pub struct Sdot4Op {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    #[attr(default = "false")]
    pub clamp: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
