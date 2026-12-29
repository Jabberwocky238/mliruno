use super::*;

/// `addsubps`（寄存器、寄存器）
#[mlir::op(
    "x86.addsubps_rr",
    asmfmt = "addsubps $dst:xmm1, $src2:xmm2",
    mcfmt = "F2 0F D0 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct AddsubpsRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
