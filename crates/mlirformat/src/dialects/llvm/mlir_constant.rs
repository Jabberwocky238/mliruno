use super::*;

#[mlir::op(
    "llvm.mlir.constant",
    format = "`(` $value `)` attr-dict `:` type($res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike)
)]
pub struct ConstantOp {
    pub value: Attribute<'static>,
    pub res: Type<'static>,
}
