use super::*;

/// `addsd`（寄存器、寄存器）
#[mlir::op(
    "x86.addsd_rr",
    asmfmt = "addsd $dst:xmm1, $src2:xmm2",
    mcfmt = "F2 0F 58 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct AddsdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
