use super::*;

/// `pfrcp`（寄存器、寄存器）
#[mlir::op(
    "x86.pfrcp_rr",
    asmfmt = "pfrcp $dst:mm1, $src1:mm2",
    mcfmt = "0F 0F /r(dst, src1) 96"
)]
#[derive(PartialEq)]
pub struct PfrcpRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Mmx,
}
