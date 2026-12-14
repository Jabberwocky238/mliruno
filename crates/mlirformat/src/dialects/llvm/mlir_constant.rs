use super::*;

#[mlir::op(
    "llvm.mlir.constant",
    format = "`(` $value `)` attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike, NoMemoryEffect, LLVM_Type(res), Constant(value, res))
)]
pub struct ConstantOp {
    pub value: Attribute<'static>,
    pub res: Type<'static>,
}

impl crate::ConstantLike<'_> for ConstantOp {
    fn value(&self) -> &Attribute<'static> {
        &self.value
    }
}
