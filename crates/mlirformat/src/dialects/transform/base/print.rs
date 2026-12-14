use super::*;

#[mlir::op(
    "transform.print",
    format = "$target attr-dict (`:` type($target)^)?",
    traits(TransformOpInterface, TransformHandleTypeInterface(target), StrAttr(name))
)]
pub struct PrintOp {
    pub target: Option<ValueId>,
    pub name: Option<Attribute<'static>>,
    pub assume_verified: bool,
    pub use_local_scope: bool,
    pub skip_regions: bool,
}
