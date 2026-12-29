use super::*;

/// `vcmpsd`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vcmpsd_rrri",
    asmfmt = "vcmpsd $dst:xmm1, $src1:xmm2, $src2:xmm3, $imm:imm8",
    mcfmt = "VEX.LIG.F2.0F.WIG(src1) C2 /r(dst, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct VcmpsdRrri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
