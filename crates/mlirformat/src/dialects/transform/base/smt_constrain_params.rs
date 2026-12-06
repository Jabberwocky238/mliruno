use super::*;

#[mlir::op(
    "transform.smt.constrain_params",
    format = "`(` $params `)` attr-dict `:` functional-type(operands, results) $body",
    traits(SingleBlock)
)]
pub struct ConstrainParamsOp {
    pub params: Vec<ValueId>,
    #[region]
    pub body: RegionId,
    pub results: Vec<Type<'static>>,
}
