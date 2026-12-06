use super::*;

#[mlir::op(
    "transform.annotate",
    format = "$target $name attr-dict (`=` $param^)?`:` type($target) (`,` type($param)^)?"
)]
pub struct AnnotateOp {
    #[slot(target_ty)]
    pub target: ValueId,
    pub name: Attribute<'static>,
    #[slot(param_ty)]
    pub param: Option<ValueId>,
    pub target_ty: Type<'static>,
    pub param_ty: Option<Type<'static>>,
}
