use super::*;

#[mlir::op(
    "gpu.spgemm_work_estimation_or_compute",
    format = "async($asyncToken, $asyncDependencies) `{` $kind `}` $spmatA (`{` $modeA^ `}`)? `,` $spmatB (`{` $modeB^ `}`)? `,` $spmatC `,` $desc `,` $bufferSz `,` $buffer attr-dict `:` $computeType `into` type($buffer)",
)]
pub struct SpGEMMWorkEstimationOrComputeOp {
    #[name = "asyncDependencies"]
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies: Vec<ValueId>,
    #[dtype(is = "!gpu.sparse.spgemmop_handle")]
    pub desc: ValueId,
    #[name = "spmatA"]
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat_a: ValueId,
    #[name = "spmatB"]
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat_b: ValueId,
    #[name = "spmatC"]
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat_c: ValueId,
    #[name = "bufferSz"]
    #[dtype(is = index)]
    pub buffer_sz: ValueId,
    pub buffer: ValueId,
    #[attr(name = "modeA", dialect = "gpu<mat_transpose_mode", default = "NON_TRANSPOSE")]
    pub mode_a: Option<Attribute<'static>>,
    #[attr(name = "modeB", dialect = "gpu<mat_transpose_mode", default = "NON_TRANSPOSE")]
    pub mode_b: Option<Attribute<'static>>,
    #[attr(name = "computeType")]
    pub compute_type: Attribute<'static>,
    #[attr(dialect = "gpu<spgemm_work_estimation_or_compute_kind")]
    pub kind: Attribute<'static>,
    #[dtype(name = "bufferSzNew", is = index)]
    pub buffer_sz_new: Type<'static>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
