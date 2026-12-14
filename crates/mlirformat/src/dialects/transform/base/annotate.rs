use super::*;

#[mlir::op(
    "transform.annotate",
    format = "$target $name attr-dict (`=` $param^)?`:` type($target) (`,` type($param)^)?",
    traits(TransformOpInterface, TransformHandleTypeInterface(target), TransformParamTypeInterface(param), StrAttr(name))
)]
pub struct AnnotateOp {
    pub target: ValueId,
    pub name: Attribute<'static>,
    pub param: Option<ValueId>,
}
