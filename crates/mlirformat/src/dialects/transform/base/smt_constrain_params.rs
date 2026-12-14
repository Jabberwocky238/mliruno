use super::*;

#[mlir::op(
    "transform.smt.constrain_params",
    format = "`(` $params `)` attr-dict `:` functional-type(operands, results) $body",
    traits(TransformOpInterface, SingleBlock)
)]
pub struct ConstrainParamsOp {
    pub params: Vec<ValueId>,
    pub body: RegionId,
    pub results: Vec<Type<'static>>,
}
