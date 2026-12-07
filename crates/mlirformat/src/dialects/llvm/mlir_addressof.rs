use super::*;

#[mlir::op(
    "llvm.mlir.addressof",
    format = "$global_name attr-dict `:` qualified(type($res))",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike, NoMemoryEffect)
)]
pub struct AddressOfOp {
    pub global_name: Attribute<'static>,
    pub res: Type<'static>,
}
