use super::*;

/// `pmaddubsw`（寄存器、寄存器）
#[mlir::op(
    "x86.pmaddubsw_rr",
    asmfmt = "pmaddubsw $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 38 04 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PmaddubswRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
