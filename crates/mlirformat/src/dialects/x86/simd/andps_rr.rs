use super::*;

/// `andps`（寄存器、寄存器）
#[mlir::op(
    "x86.andps_rr",
    asmfmt = "andps $dst:xmm1, $src2:xmm2",
    mcfmt = "0F 54 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct AndpsRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
