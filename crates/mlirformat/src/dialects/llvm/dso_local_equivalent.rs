use super::*;

#[mlir::op(
    "llvm.dso_local_equivalent",
    format = "$function_name attr-dict `:` qualified(type($res))",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike, NoMemoryEffect)
)]
pub struct DSOLocalEquivalentOp {
    pub function_name: Attribute<'static>,
    pub res: Type<'static>,
}
