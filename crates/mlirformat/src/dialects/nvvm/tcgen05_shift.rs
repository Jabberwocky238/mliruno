use super::*;

use mlircontext::Attr;

/// Tcgen05 shift operation
#[mlir::op(
    "nvvm.tcgen05.shift",
    format = "$taddr attr-dict `:` type(operands)",
    traits(LLVM_PointerInAddressSpace<6>(taddr))
)]
pub struct Tcgen05ShiftOp {
    pub taddr: ValueId,
    #[attr(dialect = "nvvm.cta_group", default = "<CTA_1>")]
    pub group: Option<Attr>,
}
