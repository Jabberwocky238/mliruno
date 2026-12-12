use super::*;

#[mlir::op(
    "tensor.splat",
    asm_name = "splat",
    format = "$input (`[` $dynamicSizes^ `]`)? attr-dict `:` type($aggregate)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, DynamicSizes(dynamic_sizes, aggregate))
)]
pub struct SplatOp {
    #[dtype(el = aggregate)]
    pub input: ValueId,
    #[name = "dynamicSizes"]
    #[dtype(is = index)]
    pub dynamic_sizes: Vec<ValueId>,
    pub aggregate: Type<'static>,
}
