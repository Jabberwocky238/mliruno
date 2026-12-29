use super::*;

/// `vpinsrb`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vpinsrb_rrri",
    asmfmt = "vpinsrb $dst:xmm1, $src1:xmm2, $src2:r32, $imm:imm8 \
        | vpinsrb $dst:xmm1, $src1:xmm2, $src2:r32, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.WIG(src1) 20 /r(dst, src2) ib(imm) \
        | EVEX.128.66.0F3A.W0(src1) 20 /r(dst, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct VpinsrbRrri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
