use super::*;

#[mlir::op(
    "rocdl.permlanex16",
    format = "attr-dict $old `,` $src0 `,` $src1 `,` $src2 `,` $fi `,` $boundControl `:` type($src0) `,` type($src1)",
    traits(AllTypesMatch(res, old, src0), AllTypesMatch(src1, src2), I1Attr(fi), I1Attr(bound_control))
)]
pub struct PermlaneX16Op {
    pub old: ValueId,
    pub src0: ValueId,
    pub src1: ValueId,
    pub src2: ValueId,
    #[attr(int = "i1")]
    pub fi: Attribute<'static>,
    #[name = "boundControl"]
    #[attr(int = "i1")]
    pub bound_control: Attribute<'static>,
    pub res: Type<'static>,
}
