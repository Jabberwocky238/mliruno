use super::*;

#[mlir::op(
    "transform.tune.knob",
    format = "`<` $name `>` (`=` $selected^ `from`)? `options` `=` $options attr-dict `->` type(results)",
    traits(TransformOpInterface, TransformParamTypeInterface(result), Knob(options, selected))
)]
pub struct KnobOp {
    pub name: Attribute<'static>,
    pub options: Attribute<'static>,
    pub selected: Option<Attribute<'static>>,
    pub result: Type<'static>,
}
