use super::*;

/// `aesenc`（寄存器、寄存器）
#[mlir::op(
    "x86.aesenc_rr",
    asmfmt = "aesenc $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 38 DC /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct AesencRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
