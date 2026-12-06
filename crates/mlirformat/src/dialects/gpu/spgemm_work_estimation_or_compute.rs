use super::*;

#[mlir::op(
    "gpu.spgemm_work_estimation_or_compute",
    format = "async($asyncToken, $asyncDependencies) `{` $kind `}` $spmatA (`{` $modeA^ `}`)? `,` $spmatB (`{` $modeB^ `}`)? `,` $spmatC `,` $desc `,` $bufferSz `,` $buffer attr-dict `:` $computeType `into` type($buffer)",
    results(
        buffer_sz_new,
        async_token
    )
)]
pub struct SpGEMMWorkEstimationOrComputeOp {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(desc_ty)]
    pub desc: ValueId,
    #[slot(spmat_a_ty, name = "spmatA")]
    pub spmat_a: ValueId,
    #[slot(spmat_b_ty, name = "spmatB")]
    pub spmat_b: ValueId,
    #[slot(spmat_c_ty, name = "spmatC")]
    pub spmat_c: ValueId,
    #[slot(buffer_sz_ty, name = "bufferSz")]
    pub buffer_sz: ValueId,
    #[slot(buffer_ty)]
    pub buffer: ValueId,
    #[attr(name = "modeA", dialect = "gpu<mat_transpose_mode", default = "NON_TRANSPOSE")]
    pub mode_a: Option<Attribute<'static>>,
    #[attr(name = "modeB", dialect = "gpu<mat_transpose_mode", default = "NON_TRANSPOSE")]
    pub mode_b: Option<Attribute<'static>>,
    #[attr(name = "computeType")]
    pub compute_type: Attribute<'static>,
    #[attr(dialect = "gpu<spgemm_work_estimation_or_compute_kind")]
    pub kind: Attribute<'static>,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'static>,
    #[dtype(is = "!gpu.sparse.spgemmop_handle")]
    pub desc_ty: Type<'static>,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat_a_ty: Type<'static>,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat_b_ty: Type<'static>,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat_c_ty: Type<'static>,
    #[dtype(is = index)]
    pub buffer_sz_ty: Type<'static>,
    pub buffer_ty: Type<'static>,
    #[dtype(name = "bufferSzNew", is = index)]
    pub buffer_sz_new: Type<'static>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
