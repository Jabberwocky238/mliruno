use super::*;

/// `vpblendd`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vpblendd_rrri",
    asmfmt = "vpblendd $dst:xmm1, $src1:xmm2, $src2:xmm3, $imm:imm8 \
        | vpblendd $dst:ymm1, $src1:ymm2, $src2:ymm3, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.W0(src1) 02 /r(dst, src2) ib(imm) \
        | VEX.256.66.0F3A.W0(src1) 02 /r(dst, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct VpblenddRrri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
