use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.tune.knob",
    format = "`<` $name `>` (`=` $selected^ `from`)? `options` `=` $options attr-dict `->` type(results)",
    traits(TransformOpInterface, TransformParamTypeInterface(result), Knob(options, selected))
)]
pub struct KnobOp {
    pub name: Attr,
    pub options: Attr,
    pub selected: Option<Attr>,
    pub result: Ty,
}
