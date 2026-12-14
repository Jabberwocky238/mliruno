use super::*;

#[mlir::op(
    "nvvm.griddepcontrol",
    format = "$kind attr-dict",
    traits(AnyAttrOf<(NVVM_GridDepActionAttr,)>(kind))
)]
pub struct GriddepcontrolOp {
    #[attr(dialect = "nvvm<grid_dep_action")]
    pub kind: Attribute<'static>,
}
