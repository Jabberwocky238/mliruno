use super::*;

#[mlir::op(
    "tensor.splat",
    format = "$input (`[` $dynamicSizes^ `]`)? attr-dict `:` type($aggregate)",
    traits(Pure, DynamicSizes(dynamic_sizes, aggregate))
)]
pub struct SplatOp {
    #[dtype(map(aggregate, crate::Shaped::elem_of))]
    pub input: ValueId,
    #[name = "dynamicSizes"]
    #[dtype(is = index)]
    pub dynamic_sizes: Vec<ValueId>,
    pub aggregate: Ty,
}

impl SplatOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(|_, _| alloc::vec![Some("splat".into())]);
}
