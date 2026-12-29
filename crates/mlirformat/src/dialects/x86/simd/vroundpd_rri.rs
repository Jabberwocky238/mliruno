use super::*;

/// `vroundpd`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vroundpd_rri",
    asmfmt = "vroundpd $dst:xmm1, $src1:xmm2, $imm:imm8 \
        | vroundpd $dst:ymm1, $src1:ymm2, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.WIG 09 /r(dst, src1) ib(imm) \
        | VEX.256.66.0F3A.WIG 09 /r(dst, src1) ib(imm)"
)]
#[derive(PartialEq)]
pub struct VroundpdRri {
    pub src1: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
