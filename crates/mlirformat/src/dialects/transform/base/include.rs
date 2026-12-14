use super::*;

#[mlir::op(
    "transform.include",
    format = "$target `failures` `(` $failure_propagation_mode `)``(` $operands `)` attr-dict `:` functional-type($operands, $results)",
    traits(TransformOpInterface, AnyTypeOf<Transform_AnyHandleOrParam>(operands), AnyTypeOf<Transform_AnyHandleOrParam>(results), AnyAttrOf<(SymbolRefAttr,)>(target))
)]
pub struct IncludeOp {
    pub target: Attribute<'static>,
    pub failure_propagation_mode: FailurePropagationMode,
    pub operands: Vec<ValueId>,
    pub arg_attrs: Option<Attribute<'static>>,
    pub res_attrs: Option<Attribute<'static>>,
    pub results: Vec<Type<'static>>,
}
