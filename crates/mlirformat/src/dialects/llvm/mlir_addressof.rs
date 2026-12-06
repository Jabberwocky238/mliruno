use super::*;

#[mlir::op(
    "llvm.mlir.addressof",
    format = "$global_name attr-dict `:` qualified(type($res))",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike)
)]
pub struct AddressOfOp {
    pub global_name: Attribute<'static>,
    pub res: Type<'static>,
}
