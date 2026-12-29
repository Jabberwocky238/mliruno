use super::*;

/// `andnpd`（寄存器、寄存器）
#[mlir::op(
    "x86.andnpd_rr",
    asmfmt = "andnpd $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 55 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct AndnpdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
