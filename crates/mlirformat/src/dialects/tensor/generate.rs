use super::*;

#[mlir::op(
    "tensor.generate",
    format = "$dynamicExtents $body attr-dict `:` type($result)",
    traits(HasRecursiveMemoryEffects, SingleBlock, DynamicSizes(dynamic_extents, result)),
    verify(GenerateBody(body, result))
)]
pub struct GenerateOp {
    #[name = "dynamicExtents"]
    #[dtype(is = index)]
    pub dynamic_extents: Vec<ValueId>,
    pub body: RegionId,
    pub result: Ty,
}

impl GenerateOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(|_, _| alloc::vec![Some("generated".into())]);
}
