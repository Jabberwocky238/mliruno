use super::*;

#[mlir::op(
    "llvm.dso_local_equivalent",
    format = "$function_name attr-dict `:` qualified(type($res))",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike)
)]
pub struct DSOLocalEquivalentOp {
    pub function_name: Attribute<'static>,
    pub res: Type<'static>,
}
