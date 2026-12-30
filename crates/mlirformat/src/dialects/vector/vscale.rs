use super::*;

#[mlir::op(
    "vector.vscale",
    format = "attr-dict",
    traits(Pure, Index(res))
)]
pub struct VectorScaleOp {
    #[dtype(is = index)]
    pub res: Ty,
}

impl VectorScaleOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(|_, _| alloc::vec![Some("vscale".into())]);
}
