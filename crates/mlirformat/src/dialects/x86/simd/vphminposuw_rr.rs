use super::*;

/// `vphminposuw`（寄存器、寄存器）
#[mlir::op(
    "x86.vphminposuw_rr",
    asmfmt = "vphminposuw $dst:xmm1, $src1:xmm2",
    mcfmt = "VEX.128.66.0F38.WIG 41 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct VphminposuwRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
