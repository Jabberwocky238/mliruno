use super::*;

#[mlir::op(
    "gpu.spmm_buffer_size",
    format = "async($asyncToken, $asyncDependencies) $spmatA (`{` $modeA^ `}`)? `,` $dnmatB (`{` $modeB^ `}`)? `,` $dnmatC attr-dict `:` type($bufferSzs) `into` $computeType",
    traits(AttrSizedResultSegments)
)]
pub struct SpMMBufferSizeOp {
    #[name = "asyncDependencies"]
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies: Vec<ValueId>,
    #[name = "spmatA"]
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat_a: ValueId,
    #[name = "dnmatB"]
    #[dtype(is = "!gpu.sparse.dntensor_handle")]
    pub dnmat_b: ValueId,
    #[name = "dnmatC"]
    #[dtype(is = "!gpu.sparse.dntensor_handle")]
    pub dnmat_c: ValueId,
    #[attr(name = "modeA", dialect = "gpu<mat_transpose_mode", default = "NON_TRANSPOSE")]
    pub mode_a: Option<Attribute<'static>>,
    #[attr(name = "modeB", dialect = "gpu<mat_transpose_mode", default = "NON_TRANSPOSE")]
    pub mode_b: Option<Attribute<'static>>,
    #[attr(name = "computeType")]
    pub compute_type: Attribute<'static>,
    #[dtype(name = "bufferSzs", is = index)]
    pub buffer_szs: Vec<Type<'static>>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
