use super::*;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.sudot8",
    format = "$a `,` $b `,` $c attr-dict `:` functional-type(operands, $res)",
    traits(Pure, I32(a), I32(b), I32(c), I32(res), I1Attr(sign_a), I1Attr(sign_b), I1Attr(clamp))
)]
pub struct Sudot8Op {
    #[name = "signA"]
    #[attr(default = "false")]
    pub sign_a: Option<Attr>,
    pub a: ValueId,
    #[name = "signB"]
    #[attr(default = "false")]
    pub sign_b: Option<Attr>,
    pub b: ValueId,
    pub c: ValueId,
    #[attr(default = "false")]
    pub clamp: Option<Attr>,
    pub res: Ty,
}
