use super::*;

#[mlir::op(
    "rocdl.mbcnt.lo",
    format = "$in0 `,` $in1 attr-dict `:` `(` type($in0) `,` type($in1) `)` `->` type($res)",
    traits(Pure, I32(in0), I32(in1), I32(res))
)]
pub struct MbcntLoOp {
    pub in0: ValueId,
    pub in1: ValueId,
    pub arg_attrs: Option<Attribute<'static>>,
    pub res_attrs: Option<Attribute<'static>>,
    pub res: Ty,
}
