use super::*;

#[mlir::op(
    "rocdl.sudot8",
    format = "$a `,` $b `,` $c attr-dict `:` functional-type(operands, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, I32(a), I32(b), I32(c), I32(res), I1Attr(sign_a), I1Attr(sign_b), I1Attr(clamp))
)]
pub struct Sudot8Op {
    #[name = "signA"]
    #[attr(default = "false")]
    pub sign_a: Option<Attribute<'static>>,
    pub a: ValueId,
    #[name = "signB"]
    #[attr(default = "false")]
    pub sign_b: Option<Attribute<'static>>,
    pub b: ValueId,
    pub c: ValueId,
    #[attr(default = "false")]
    pub clamp: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
