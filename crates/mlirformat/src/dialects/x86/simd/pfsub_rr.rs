use super::*;

/// `pfsub`（寄存器、寄存器）
#[mlir::op(
    "x86.pfsub_rr",
    asmfmt = "pfsub $dst:mm1, $src2:mm2",
    mcfmt = "0F 0F /r({dst, src1}, src2) 9A"
)]
#[derive(PartialEq)]
pub struct PfsubRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
