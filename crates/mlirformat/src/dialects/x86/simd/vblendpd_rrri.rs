use super::*;

/// `vblendpd`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vblendpd_rrri",
    asmfmt = "vblendpd $dst:xmm1, $src1:xmm2, $src2:xmm3, $imm:imm8 \
        | vblendpd $dst:ymm1, $src1:ymm2, $src2:ymm3, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.WIG(src1) 0D /r(dst, src2) ib(imm) \
        | VEX.256.66.0F3A.WIG(src1) 0D /r(dst, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct VblendpdRrri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
