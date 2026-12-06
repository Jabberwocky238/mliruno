use super::*;

#[mlir::op(
    "transform.smt.constrain_params",
    format = "`(` $params `)` attr-dict `:` functional-type(operands, results) $body",
    results(results),
    traits(SingleBlock)
)]
pub struct ConstrainParamsOp {
    #[slot(params_ty)]
    pub params: Vec<ValueId>,
    #[region]
    pub body: RegionId,
    pub params_ty: Vec<Type<'static>>,
    pub results: Vec<Type<'static>>,
}
