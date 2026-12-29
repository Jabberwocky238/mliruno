use super::*;

/// `cwde`（无操作数）
#[mlir::op(
    "x86.cwde",
    asmfmt = "cwde",
    mcfmt = "98 o32"
)]
#[derive(PartialEq)]
pub struct Cwde {
    pub ax: ValueId,
    #[dtype]
    pub eax_out: Gpr,
}
