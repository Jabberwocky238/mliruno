use super::*;

#[mlir::op(
    "transform.annotate",
    format = "$target $name attr-dict (`=` $param^)?`:` type($target) (`,` type($param)^)?",
    traits(TransformHandleTypeInterface(target), TransformParamTypeInterface(param))
)]
pub struct AnnotateOp {
    pub target: ValueId,
    pub name: Attribute<'static>,
    pub param: Option<ValueId>,
}
