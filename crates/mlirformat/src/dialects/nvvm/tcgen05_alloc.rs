use super::*;

use mlircontext::Attr;

/// Tcgen05 alloc operation
#[mlir::op(
    "nvvm.tcgen05.alloc",
    format = "$addr `,` $nCols attr-dict `:` type(operands)",
    traits(AnyTypeOf<(LLVM_AnyPointer, LLVM_PointerInAddressSpace<3>)>(addr), I32(n_cols))
)]
pub struct Tcgen05AllocOp {
    pub addr: ValueId,
    #[name = "nCols"]
    pub n_cols: ValueId,
    #[attr(dialect = "nvvm.cta_group", default = "<CTA_1>")]
    pub group: Option<Attr>,
}
