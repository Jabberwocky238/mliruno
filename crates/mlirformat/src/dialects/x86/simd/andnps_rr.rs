use super::*;

/// `andnps`（寄存器、寄存器）
#[mlir::op(
    "x86.andnps_rr",
    asmfmt = "andnps $dst:xmm1, $src2:xmm2",
    mcfmt = "0F 55 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct AndnpsRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
