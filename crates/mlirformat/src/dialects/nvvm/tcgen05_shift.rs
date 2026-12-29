use super::*;

/// Tcgen05 shift operation
#[mlir::op(
    "nvvm.tcgen05.shift",
    format = "$taddr attr-dict `:` type(operands)",
    traits(LLVM_PointerInAddressSpace<6>(taddr))
)]
pub struct Tcgen05ShiftOp {
    pub taddr: ValueId,
    #[attr(default = "cta_1")]
    pub group: Option<CTAGroupKind>,
}
