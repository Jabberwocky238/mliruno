use super::*;

/// `cbw`（无操作数）
#[mlir::op(
    "x86.cbw",
    asmfmt = "cbw",
    mcfmt = "66 98 o16"
)]
#[derive(PartialEq)]
pub struct Cbw {
    pub al: ValueId,
    #[dtype]
    pub ax_out: Gpr,
}
