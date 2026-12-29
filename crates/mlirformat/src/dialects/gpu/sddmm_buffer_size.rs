use super::*;

use mlircontext::Attr;

#[mlir::op(
    "gpu.sddmm_buffer_size",
    format = "async($asyncToken, $asyncDependencies) $dnmatA (`{` $modeA^ `}`)? `,` $dnmatB (`{` $modeB^ `}`)? `,` $spmatC attr-dict `into` $computeType",
    traits(AnyTypeOf<GPU_AsyncToken>(async_dependencies, async_token), AnyTypeOf<GPU_SparseDnTensorHandle>(dnmat_a, dnmat_b), AnyTypeOf<GPU_SparseSpMatHandle>(spmat_c), TypeAttr(compute_type), Index(buffer_sz))
)]
pub struct SDDMMBufferSizeOp {
    #[name = "asyncDependencies"]
    #[dtype(is = AsyncToken)]
    pub async_dependencies: Vec<ValueId>,
    #[name = "dnmatA"]
    #[dtype(is = SparseDnTensorHandle)]
    pub dnmat_a: ValueId,
    #[name = "dnmatB"]
    #[dtype(is = SparseDnTensorHandle)]
    pub dnmat_b: ValueId,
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
    #[name = "bufferSz"]
    #[dtype(is = index)]
    pub buffer_sz: Ty,
    #[name = "asyncToken"]
    #[dtype(is = AsyncToken)]
    pub async_token: Option<Ty>,
}
