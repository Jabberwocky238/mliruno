use super::*;

#[mlir::op(
    "tensor.empty",
    format = "`(`$dynamicSizes`)` attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, DynamicSizes(dynamic_sizes, result))
)]
pub struct EmptyOp {
    #[name = "dynamicSizes"]
    #[dtype(is = index)]
    pub dynamic_sizes: Vec<ValueId>,
    pub result: Type<'static>,
}
