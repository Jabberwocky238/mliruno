use super::*;

#[mlir::op(
    "gpu.spmm_buffer_size",
    format = "async($asyncToken, $asyncDependencies) $spmatA (`{` $modeA^ `}`)? `,` $dnmatB (`{` $modeB^ `}`)? `,` $dnmatC attr-dict `:` type($bufferSzs) `into` $computeType",
    results(
        buffer_szs,
        async_token
    ),
    traits(AttrSizedResultSegments)
)]
pub struct SpMMBufferSizeOp {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(spmat_a_ty, name = "spmatA")]
    pub spmat_a: ValueId,
    #[slot(dnmat_b_ty, name = "dnmatB")]
    pub dnmat_b: ValueId,
    #[slot(dnmat_c_ty, name = "dnmatC")]
    pub dnmat_c: ValueId,
    #[attr(name = "modeA", dialect = "gpu<mat_transpose_mode", default = "NON_TRANSPOSE")]
    pub mode_a: Option<Attribute<'static>>,
    #[attr(name = "modeB", dialect = "gpu<mat_transpose_mode", default = "NON_TRANSPOSE")]
    pub mode_b: Option<Attribute<'static>>,
    #[attr(name = "computeType")]
    pub compute_type: Attribute<'static>,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'static>,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat_a_ty: Type<'static>,
    #[dtype(is = "!gpu.sparse.dntensor_handle")]
    pub dnmat_b_ty: Type<'static>,
    #[dtype(is = "!gpu.sparse.dntensor_handle")]
    pub dnmat_c_ty: Type<'static>,
    #[dtype(name = "bufferSzs", is = index)]
    pub buffer_szs: Vec<Type<'static>>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
