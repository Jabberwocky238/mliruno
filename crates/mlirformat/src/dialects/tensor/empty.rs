use super::*;

#[mlir::op(
    "tensor.empty",
    format = "`(`$dynamicSizes`)` attr-dict `:` type($result)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct EmptyOp {
    #[slot(dynamic_sizes_ty, name = "dynamicSizes")]
    pub dynamic_sizes: Vec<ValueId>,
    #[dtype(is = index)]
    pub dynamic_sizes_ty: Type<'static>,
    pub result: Type<'static>,
}
