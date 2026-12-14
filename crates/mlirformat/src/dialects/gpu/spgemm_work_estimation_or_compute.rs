use super::*;

#[mlir::op(
    "gpu.spgemm_work_estimation_or_compute",
    format = "async($asyncToken, $asyncDependencies) `{` $kind `}` $spmatA (`{` $modeA^ `}`)? `,` $spmatB (`{` $modeB^ `}`)? `,` $spmatC `,` $desc `,` $bufferSz `,` $buffer attr-dict `:` $computeType `into` type($buffer)",
    traits(AnyTypeOf<GPU_AsyncToken>(async_dependencies, async_token), AnyTypeOf<GPU_SparseSpGEMMOpHandle>(desc), AnyTypeOf<GPU_SparseSpMatHandle>(spmat_a, spmat_b, spmat_c), TypeAttr(compute_type), Index(buffer_sz, buffer_sz_new), AnyMemRef(buffer))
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
    #[name = "modeA"]
    #[attr(dialect = "gpu<mat_transpose_mode", default = "NON_TRANSPOSE")]
    pub mode_a: Option<Attribute<'static>>,
    #[name = "modeB"]
    #[attr(dialect = "gpu<mat_transpose_mode", default = "NON_TRANSPOSE")]
    pub mode_b: Option<Attribute<'static>>,
    #[name = "computeType"]
    pub compute_type: Attribute<'static>,
    #[attr(dialect = "gpu<spgemm_work_estimation_or_compute_kind")]
    pub kind: Attribute<'static>,
    #[name = "bufferSzNew"]
    #[dtype(is = index)]
    pub buffer_sz_new: Type<'static>,
    #[name = "asyncToken"]
    #[dtype(is = "!gpu.async.token")]
    pub async_token: Option<Type<'static>>,
}
