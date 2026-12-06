use super::*;

#[mlir::op(
    "tensor.splat",
    asm_name = "splat",
    format = "$input (`[` $dynamicSizes^ `]`)? attr-dict `:` type($aggregate)",
    results(aggregate),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct SplatOp {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(dynamic_sizes_ty, name = "dynamicSizes")]
    pub dynamic_sizes: Vec<ValueId>,
    #[dtype(el = aggregate)]
    pub input_ty: Type<'static>,
    #[dtype(is = index)]
    pub dynamic_sizes_ty: Type<'static>,
    pub aggregate: Type<'static>,
}
