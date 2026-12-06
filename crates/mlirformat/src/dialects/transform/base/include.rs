use super::*;

#[mlir::op(
    "transform.include",
    format = "$target `failures` `(` $failure_propagation_mode `)``(` $operands `)` attr-dict `:` functional-type($operands, $results)",
    results(results)
)]
pub struct IncludeOp {
    pub target: Attribute<'static>,
    #[attr(int = "i32")]
    pub failure_propagation_mode: FailurePropagationMode,
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub arg_attrs: Option<Attribute<'static>>,
    pub res_attrs: Option<Attribute<'static>>,
    pub operands_ty: Vec<Type<'static>>,
    pub results: Vec<Type<'static>>,
}
