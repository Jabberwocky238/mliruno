use super::*;

#[mlir::op(
    "rocdl.wmma.f16.16x16x16.f16",
    format = "$a `,` $b `,` $c attr-dict `:` functional-type(operands, $res)",
    traits(LLVM_ScalarOrVectorOf<F16>(a), LLVM_ScalarOrVectorOf<F16>(b), LLVM_ScalarOrVectorOf<F16>(c), LLVM_ScalarOrVectorOf<F16>(res), I1Attr(opsel))
)]
pub struct WmmaF1616x16x16F16Op {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    #[attr(default = "false")]
    pub opsel: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
