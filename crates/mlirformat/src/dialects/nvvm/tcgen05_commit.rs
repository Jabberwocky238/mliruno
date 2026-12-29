use super::*;

use mlircontext::Attr;

/// Tcgen05 commit operations
#[mlir::op(
    "nvvm.tcgen05.commit",
    format = "$addr (`,` `multicast_mask` `=` $multicastMask^)? attr-dict `:` type(operands)",
    traits(AnyTypeOf<(LLVM_AnyPointer, LLVM_PointerInAddressSpace<3>)>(addr), I16(multicast_mask))
)]
pub struct Tcgen05CommitOp {
    pub addr: ValueId,
    #[name = "multicastMask"]
    pub multicast_mask: Option<ValueId>,
    #[attr(dialect = "nvvm.cta_group", default = "<CTA_1>")]
    pub group: Option<Attr>,
}
