use super::*;

#[mlir::op(
    "gpu.sddmm_buffer_size",
    format = "async($asyncToken, $asyncDependencies) $dnmatA (`{` $modeA^ `}`)? `,` $dnmatB (`{` $modeB^ `}`)? `,` $spmatC attr-dict `into` $computeType",
)]
pub struct SDDMMBufferSizeOp {
    #[name = "asyncDependencies"]
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies: Vec<ValueId>,
    #[name = "dnmatA"]
    #[dtype(is = "!gpu.sparse.dntensor_handle")]
    pub dnmat_a: ValueId,
    #[name = "dnmatB"]
    #[dtype(is = "!gpu.sparse.dntensor_handle")]
    pub dnmat_b: ValueId,
    #[name = "spmatC"]
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat_c: ValueId,
    #[name = "modeA"]
    #[attr(dialect = "gpu<mat_transpose_mode", default = "NON_TRANSPOSE")]
    pub mode_a: Option<Attribute<'static>>,
    #[name = "modeB"]
    #[attr(dialect = "gpu<mat_transpose_mode", default = "NON_TRANSPOSE")]
    pub mode_b: Option<Attribute<'static>>,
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
