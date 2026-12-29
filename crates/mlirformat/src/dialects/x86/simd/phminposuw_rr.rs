use super::*;

/// `phminposuw`（寄存器、寄存器）
#[mlir::op(
    "x86.phminposuw_rr",
    asmfmt = "phminposuw $dst:xmm1, $src1:xmm2",
    mcfmt = "66 0F 38 41 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct PhminposuwRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
