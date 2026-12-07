use super::*;

#[mlir::op(
    "llvm.mlir.constant",
    format = "`(` $value `)` attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike, NoMemoryEffect)
)]
pub struct ConstantOp {
    pub value: Attribute<'static>,
    pub res: Type<'static>,
}
