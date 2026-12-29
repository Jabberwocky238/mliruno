use super::*;

/// `pswapd`（寄存器、寄存器）
#[mlir::op(
    "x86.pswapd_rr",
    asmfmt = "pswapd $dst:mm1, $src1:mm2",
    mcfmt = "0F 0F /r(dst, src1) BB"
)]
#[derive(PartialEq)]
pub struct PswapdRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Mmx,
}
