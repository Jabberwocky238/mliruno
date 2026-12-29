use super::*;

#[mlir::op(
    "nvvm.griddepcontrol",
    format = "$kind attr-dict"
)]
pub struct GriddepcontrolOp {
    pub kind: GridDepActionKind,
}
