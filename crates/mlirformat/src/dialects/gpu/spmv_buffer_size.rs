use super::*;

#[mlir::op(
    "gpu.spmv_buffer_size",
    format = "async($asyncToken, $asyncDependencies) $spmatA (`{` $modeA^ `}`)? `,` $dnX `,` $dnY attr-dict `into` $computeType",
)]
pub struct SpMVBufferSizeOp {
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
    #[name = "modeA"]
    #[attr(dialect = "gpu<mat_transpose_mode", default = "NON_TRANSPOSE")]
    pub mode_a: Option<Attribute<'static>>,
    #[name = "computeType"]
    #[attr]
    pub compute_type: Attribute<'static>,
    #[name = "bufferSz"]
    #[dtype(is = index)]
    pub buffer_sz: Type<'static>,
    #[name = "asyncToken"]
    #[dtype(is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
