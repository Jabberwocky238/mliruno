use super::*;

#[mlir::op(
    "gpu.spmv",
    format = "async($asyncToken, $asyncDependencies) $spmatA (`{` $modeA^ `}`)? `,` $dnX `,` $dnY `,` $buffer attr-dict `:` type($buffer) `into` $computeType",
)]
pub struct SpMVOp {
    #[name = "asyncDependencies"]
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies: Vec<ValueId>,
    #[name = "spmatA"]
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat_a: ValueId,
    #[name = "dnX"]
    #[dtype(is = "!gpu.sparse.dntensor_handle")]
    pub dn_x: ValueId,
    #[name = "dnY"]
    #[dtype(is = "!gpu.sparse.dntensor_handle")]
    pub dn_y: ValueId,
    pub buffer: ValueId,
    #[name = "modeA"]
    #[attr(dialect = "gpu<mat_transpose_mode", default = "NON_TRANSPOSE")]
    pub mode_a: Option<Attribute<'static>>,
    #[name = "computeType"]
    #[attr]
    pub compute_type: Attribute<'static>,
    #[name = "asyncToken"]
    #[dtype(is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
