use super::*;

#[mlir::op(
    "gpu.spmv_buffer_size",
    format = "async($asyncToken, $asyncDependencies) $spmatA (`{` $modeA^ `}`)? `,` $dnX `,` $dnY attr-dict `into` $computeType",
    results(
        buffer_sz,
        async_token
    )
)]
pub struct SpMVBufferSizeOp {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(spmat_a_ty, name = "spmatA")]
    pub spmat_a: ValueId,
    #[slot(dn_x_ty, name = "dnX")]
    pub dn_x: ValueId,
    #[slot(dn_y_ty, name = "dnY")]
    pub dn_y: ValueId,
    #[attr(name = "modeA", dialect = "gpu<mat_transpose_mode", default = "NON_TRANSPOSE")]
    pub mode_a: Option<Attribute<'static>>,
    #[attr(name = "computeType")]
    pub compute_type: Attribute<'static>,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'static>,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat_a_ty: Type<'static>,
    #[dtype(is = "!gpu.sparse.dntensor_handle")]
    pub dn_x_ty: Type<'static>,
    #[dtype(is = "!gpu.sparse.dntensor_handle")]
    pub dn_y_ty: Type<'static>,
    #[dtype(name = "bufferSz", is = index)]
    pub buffer_sz: Type<'static>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
