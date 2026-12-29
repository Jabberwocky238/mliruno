use super::*;

/// `seto`（寄存器）
#[mlir::op(
    "x86.seto_r",
    asmfmt = "seto $dst:r8",
    mcfmt = "0F 90 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetoR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
