use super::*;

use mlircontext::Attr;

#[mlir::op(
    "gpu.spgemm_copy",
    format = "async($asyncToken, $asyncDependencies) $spmatA (`{` $modeA^ `}`)? `,` $spmatB (`{` $modeB^ `}`)? `,` $spmatC `,` $desc attr-dict `:` $computeType",
    traits(AnyTypeOf<GPU_AsyncToken>(async_dependencies, async_token), AnyTypeOf<GPU_SparseSpGEMMOpHandle>(desc), AnyTypeOf<GPU_SparseSpMatHandle>(spmat_a, spmat_b, spmat_c), TypeAttr(compute_type))
)]
pub struct SpGEMMCopyOp {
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
    #[name = "modeA"]
    #[attr(default = "NON_TRANSPOSE")]
    pub mode_a: Option<TransposeMode>,
    #[name = "modeB"]
    #[attr(default = "NON_TRANSPOSE")]
    pub mode_b: Option<TransposeMode>,
    #[name = "computeType"]
    pub compute_type: Attr,
    #[name = "asyncToken"]
    #[dtype(is = AsyncToken)]
    pub async_token: Option<Ty>,
}
