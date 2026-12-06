use super::*;

#[mlir::op(
    "vector.vscale",
    asm_name = "vscale",
    format = "attr-dict",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct VectorScaleOp {
    #[dtype(is = index)]
    pub res: Type<'static>,
}
