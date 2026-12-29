use super::*;

/// `vpinsrw`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vpinsrw_rrri",
    asmfmt = "vpinsrw $dst:xmm1, $src1:xmm2, $src2:r32, $imm:imm8 \
        | vpinsrw $dst:xmm1, $src1:xmm2, $src2:r32, $imm:imm8",
    mcfmt = "VEX.128.66.0F.WIG(src1) C4 /r(dst, src2) ib(imm) \
        | EVEX.128.66.0F.W0(src1) C4 /r(dst, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct VpinsrwRrri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
