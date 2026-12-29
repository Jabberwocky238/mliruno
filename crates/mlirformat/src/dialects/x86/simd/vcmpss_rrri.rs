use super::*;

/// `vcmpss`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vcmpss_rrri",
    asmfmt = "vcmpss $dst:xmm1, $src1:xmm2, $src2:xmm3, $imm:imm8",
    mcfmt = "VEX.LIG.F3.0F.WIG(src1) C2 /r(dst, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct VcmpssRrri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
