use super::*;

/// `addpd`（寄存器、寄存器）
#[mlir::op(
    "x86.addpd_rr",
    asmfmt = "addpd $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 58 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct AddpdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
