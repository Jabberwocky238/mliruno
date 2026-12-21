use super::*;

#[mlir::op(
    "vector.vscale",
    asm_name = "vscale",
    format = "attr-dict",
    traits(Pure, Index(res))
)]
pub struct VectorScaleOp {
    #[dtype(is = index)]
    pub res: Ty,
}
