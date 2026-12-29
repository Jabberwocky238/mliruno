use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.include",
    format = "$target `failures` `(` $failure_propagation_mode `)``(` $operands `)` attr-dict `:` functional-type($operands, $results)",
    traits(TransformOpInterface, AnyTypeOf<Transform_AnyHandleOrParam>(operands), AnyTypeOf<Transform_AnyHandleOrParam>(results), SymbolRefAttr(target))
)]
pub struct IncludeOp {
    pub target: Attr,
    pub failure_propagation_mode: FailurePropagationMode,
    pub operands: Vec<ValueId>,
    pub arg_attrs: Option<Attr>,
    pub res_attrs: Option<Attr>,
    pub results: Vec<Ty>,
}
