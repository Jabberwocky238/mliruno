use super::*;

#[mlir::op(
    "rocdl.wmma.bf16.16x16x16.bf16",
    format = "$a `,` $b `,` $c attr-dict `:` functional-type(operands, $res)",
    traits(LLVM_ScalarOrVectorOf<AnyInteger>(a), LLVM_ScalarOrVectorOf<AnyInteger>(b), LLVM_ScalarOrVectorOf<AnyInteger>(c), LLVM_ScalarOrVectorOf<AnyInteger>(res), I1Attr(opsel))
)]
pub struct WmmaBf1616x16x16Bf16Op {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    #[attr(default = "false")]
    pub opsel: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
