use super::*;

#[mlir::op(
    "gpu.sddmm",
    format = "async($asyncToken, $asyncDependencies) $dnmatA (`{` $modeA^ `}`)? `,` $dnmatB (`{` $modeB^ `}`)? `,` $spmatC `,` $buffer attr-dict `:` type($buffer) `into` $computeType",
    traits(AnyTypeOf<GPU_AsyncToken>(async_dependencies, async_token), AnyTypeOf<GPU_SparseDnTensorHandle>(dnmat_a, dnmat_b), AnyTypeOf<GPU_SparseSpMatHandle>(spmat_c), TypeAttr(compute_type), AnyMemRef(buffer))
)]
pub struct SDDMMOp {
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
    pub buffer: ValueId,
    #[name = "modeA"]
    #[attr(dialect = "gpu<mat_transpose_mode", default = "NON_TRANSPOSE")]
    pub mode_a: Option<Attribute<'static>>,
    #[name = "modeB"]
    #[attr(dialect = "gpu<mat_transpose_mode", default = "NON_TRANSPOSE")]
    pub mode_b: Option<Attribute<'static>>,
    #[name = "computeType"]
    pub compute_type: Attribute<'static>,
    #[name = "asyncToken"]
    #[dtype(is = "!gpu.async.token")]
    pub async_token: Option<Type<'static>>,
}
