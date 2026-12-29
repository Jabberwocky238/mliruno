use super::*;

/// `addsubpd`（寄存器、寄存器）
#[mlir::op(
    "x86.addsubpd_rr",
    asmfmt = "addsubpd $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F D0 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct AddsubpdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
