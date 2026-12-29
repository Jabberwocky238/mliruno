use super::*;

/// `vroundps`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vroundps_rri",
    asmfmt = "vroundps $dst:xmm1, $src1:xmm2, $imm:imm8 \
        | vroundps $dst:ymm1, $src1:ymm2, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.WIG 08 /r(dst, src1) ib(imm) \
        | VEX.256.66.0F3A.WIG 08 /r(dst, src1) ib(imm)"
)]
#[derive(PartialEq)]
pub struct VroundpsRri {
    pub src1: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
