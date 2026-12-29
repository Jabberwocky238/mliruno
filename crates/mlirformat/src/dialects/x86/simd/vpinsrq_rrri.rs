use super::*;

/// `vpinsrq`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vpinsrq_rrri",
    asmfmt = "vpinsrq $dst:xmm1, $src1:xmm2, $src2:r64, $imm:imm8 \
        | vpinsrq $dst:xmm1, $src1:xmm2, $src2:r64, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.W1(src1) 22 /r(dst, src2) ib(imm) \
        | EVEX.128.66.0F3A.W1(src1) 22 /r(dst, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct VpinsrqRrri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
