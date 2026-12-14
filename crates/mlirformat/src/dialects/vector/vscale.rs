use super::*;

#[mlir::op(
    "vector.vscale",
    asm_name = "vscale",
    format = "attr-dict",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, Index(res))
)]
pub struct VectorScaleOp {
    #[dtype(is = index)]
    pub res: Type<'static>,
}
