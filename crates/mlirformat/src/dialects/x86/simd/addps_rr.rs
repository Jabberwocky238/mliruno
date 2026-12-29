use super::*;

/// `addps`（寄存器、寄存器）
#[mlir::op(
    "x86.addps_rr",
    asmfmt = "addps $dst:xmm1, $src2:xmm2",
    mcfmt = "0F 58 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct AddpsRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
