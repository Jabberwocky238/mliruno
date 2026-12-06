use super::*;

#[mlir::op(
    "tensor.generate",
    asm_name = "generated",
    format = "$dynamicExtents $body attr-dict `:` type($result)",
    traits(HasRecursiveMemoryEffects, SingleBlock)
)]
pub struct GenerateOp {
    #[name = "dynamicExtents"]
    #[dtype(is = index)]
    pub dynamic_extents: Vec<ValueId>,
    pub body: RegionId,
    pub result: Type<'static>,
}
