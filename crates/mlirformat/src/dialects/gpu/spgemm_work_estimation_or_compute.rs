use super::*;

use mlircontext::Attr;

#[mlir::op(
    "gpu.spgemm_work_estimation_or_compute",
    format = "async($asyncToken, $asyncDependencies) `{` $kind `}` $spmatA (`{` $modeA^ `}`)? `,` $spmatB (`{` $modeB^ `}`)? `,` $spmatC `,` $desc `,` $bufferSz `,` $buffer attr-dict `:` $computeType `into` type($buffer)",
    traits(AnyTypeOf<GPU_AsyncToken>(async_dependencies, async_token), AnyTypeOf<GPU_SparseSpGEMMOpHandle>(desc), AnyTypeOf<GPU_SparseSpMatHandle>(spmat_a, spmat_b, spmat_c), TypeAttr(compute_type), Index(buffer_sz, buffer_sz_new), AnyMemRef(buffer))
)]
pub struct SpGEMMWorkEstimationOrComputeOp {
    #[name = "asyncDependencies"]
    #[dtype(is = AsyncToken)]
    pub async_dependencies: Vec<ValueId>,
    #[dtype(is = SparseSpGEMMOpHandle)]
    pub desc: ValueId,
    #[name = "spmatA"]
    #[dtype(is = SparseSpMatHandle)]
    pub spmat_a: ValueId,
    #[name = "spmatB"]
    #[dtype(is = SparseSpMatHandle)]
    pub spmat_b: ValueId,
    #[name = "spmatC"]
    #[dtype(is = SparseSpMatHandle)]
    pub spmat_c: ValueId,
    #[name = "bufferSz"]
    #[dtype(is = index)]
    pub buffer_sz: ValueId,
    pub buffer: ValueId,
    #[name = "modeA"]
    #[attr(default = "NON_TRANSPOSE")]
    pub mode_a: Option<TransposeMode>,
    #[name = "modeB"]
    #[attr(default = "NON_TRANSPOSE")]
    pub mode_b: Option<TransposeMode>,
    #[name = "computeType"]
    pub compute_type: Attr,
    pub kind: SpGEMMWorkEstimationOrComputeKind,
    #[name = "bufferSzNew"]
    #[dtype(is = index)]
    pub buffer_sz_new: Ty,
    #[name = "asyncToken"]
    #[dtype(is = AsyncToken)]
    pub async_token: Option<Ty>,
}
