use super::*;

#[mlir::op(
    "tensor.cast",
    format = "$source attr-dict `:` type($source) `to` type($dest)",
    traits(Pure, TensorCastCompatible(source, dest))
)]
pub struct CastOp {
    pub source: ValueId,
    pub dest: Ty,
}

impl CastOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(|_, _| alloc::vec![Some("cast".into())]);
}
