use super::*;

/// `sha1nexte`（寄存器、寄存器）
#[mlir::op(
    "x86.sha1nexte_rr",
    asmfmt = "sha1nexte $dst:xmm1, $src2:xmm2",
    mcfmt = "0F 38 C8 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct Sha1nexteRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
