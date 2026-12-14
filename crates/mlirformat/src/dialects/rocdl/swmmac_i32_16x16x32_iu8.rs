use super::*;

#[mlir::op(
    "rocdl.swmmac.i32.16x16x32.iu8",
    format = "$a `,` $b `,` $c `,` $index attr-dict `:` functional-type(operands, $res)",
    traits(LLVM_ScalarOrVectorOf<AnyInteger>(a), LLVM_ScalarOrVectorOf<AnyInteger>(b), LLVM_ScalarOrVectorOf<AnyInteger>(c), I32(index), LLVM_ScalarOrVectorOf<AnyInteger>(res), I1Attr(sign_a), I1Attr(sign_b), I1Attr(clamp))
)]
pub struct SwmmacI3216x16x32Iu8Op {
    #[name = "signA"]
    #[attr(default = "false")]
    pub sign_a: Option<Attribute<'static>>,
    pub a: ValueId,
    #[name = "signB"]
    #[attr(default = "false")]
    pub sign_b: Option<Attribute<'static>>,
    pub b: ValueId,
    pub c: ValueId,
    pub index: ValueId,
    #[attr(default = "false")]
    pub clamp: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
