use super::*;

#[mlir::op(
    "tensor.generate",
    asm_name = "generated",
    format = "$dynamicExtents $body attr-dict `:` type($result)",
    results(result),
    traits(HasRecursiveMemoryEffects, SingleBlock)
)]
pub struct GenerateOp {
    #[slot(dynamic_extents_ty, name = "dynamicExtents")]
    pub dynamic_extents: Vec<ValueId>,
    pub body: RegionId,
    #[dtype(is = index)]
    pub dynamic_extents_ty: Type<'static>,
    pub result: Type<'static>,
}
