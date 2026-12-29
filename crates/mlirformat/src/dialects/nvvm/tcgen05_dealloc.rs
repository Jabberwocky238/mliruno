use super::*;

/// Tcgen05 dealloc operation
#[mlir::op(
    "nvvm.tcgen05.dealloc",
    format = "$taddr `,` $nCols attr-dict `:` type(operands)",
    traits(LLVM_PointerInAddressSpace<6>(taddr), I32(n_cols))
)]
pub struct Tcgen05DeallocOp {
    pub taddr: ValueId,
    #[name = "nCols"]
    pub n_cols: ValueId,
    #[attr(default = "cta_1")]
    pub group: Option<CTAGroupKind>,
}
