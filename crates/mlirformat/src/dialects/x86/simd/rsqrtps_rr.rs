use super::*;

/// `rsqrtps`（寄存器、寄存器）
#[mlir::op(
    "x86.rsqrtps_rr",
    asmfmt = "rsqrtps $dst:xmm1, $src1:xmm2",
    mcfmt = "0F 52 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct RsqrtpsRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
