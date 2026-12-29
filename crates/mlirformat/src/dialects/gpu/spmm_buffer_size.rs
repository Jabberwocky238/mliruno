use super::*;

use mlircontext::Attr;

#[mlir::op(
    "gpu.spmm_buffer_size",
    format = "async($asyncToken, $asyncDependencies) $spmatA (`{` $modeA^ `}`)? `,` $dnmatB (`{` $modeB^ `}`)? `,` $dnmatC attr-dict `:` type($bufferSzs) `into` $computeType"
)]
pub struct SpMMBufferSizeOp {
    #[name = "asyncDependencies"]
    #[dtype(is = AsyncToken)]
    pub async_dependencies: Vec<ValueId>,
    #[name = "spmatA"]
    #[dtype(is = SparseSpMatHandle)]
    pub spmat_a: ValueId,
    #[name = "dnmatB"]
    #[dtype(is = SparseDnTensorHandle)]
    pub dnmat_b: ValueId,
    #[name = "dnmatC"]
    #[dtype(is = SparseDnTensorHandle)]
    pub dnmat_c: ValueId,
    #[name = "modeA"]
    #[attr(default = "NON_TRANSPOSE")]
    pub mode_a: Option<TransposeMode>,
    #[name = "modeB"]
    #[attr(default = "NON_TRANSPOSE")]
    pub mode_b: Option<TransposeMode>,
    #[name = "computeType"]
    pub compute_type: Attr,
    #[name = "bufferSzs"]
    #[dtype(is = index)]
    pub buffer_szs: Vec<Ty>,
    #[name = "asyncToken"]
    #[dtype(is = AsyncToken)]
    pub async_token: Option<Ty>,
}
