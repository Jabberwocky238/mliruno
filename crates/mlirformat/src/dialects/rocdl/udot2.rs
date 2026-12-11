use super::*;

#[mlir::op(
    "rocdl.udot2",
    format = "$a `,` $b `,` $c attr-dict `:` functional-type(operands, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct Udot2Op {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    #[attr(default = "false")]
    pub clamp: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
