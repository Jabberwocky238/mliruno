use super::*;

#[mlir::op(
    "transform.print",
    format = "$target attr-dict (`:` type($target)^)?"
)]
pub struct PrintOp {
    #[slot(target_ty)]
    pub target: Option<ValueId>,
    pub name: Option<Attribute<'static>>,
    #[attr]
    pub assume_verified: bool,
    #[attr]
    pub use_local_scope: bool,
    #[attr]
    pub skip_regions: bool,
    pub target_ty: Option<Type<'static>>,
}
