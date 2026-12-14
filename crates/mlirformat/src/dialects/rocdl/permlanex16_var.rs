use super::*;

#[mlir::op(
    "rocdl.permlanex16.var",
    format = "attr-dict $old `,` $src0 `,` $src1 `,` $fi `,` $boundControl `:` functional-type(operands, $res)",
    traits(I32(old), I32(src0), I32(src1), I32(res), I1Attr(fi), I1Attr(bound_control))
)]
pub struct PermlaneX16VarOp {
    pub old: ValueId,
    pub src0: ValueId,
    pub src1: ValueId,
    #[attr(int = "i1")]
    pub fi: Attribute<'static>,
    #[name = "boundControl"]
    #[attr(int = "i1")]
    pub bound_control: Attribute<'static>,
    pub res: Type<'static>,
}
