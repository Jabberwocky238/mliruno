use super::*;

#[mlir::op(
    "vector.vscale",
    asm_name = "vscale",
    format = "attr-dict",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct VectorScaleOp {
    #[dtype(is = index)]
    pub res: Type<'static>,
}
