use super::*;

/// `vpclmulqdq`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vpclmulqdq_rrri",
    asmfmt = "vpclmulqdq $dst:xmm1, $src1:xmm2, $src2:xmm3, $imm:imm8 \
        | vpclmulqdq $dst:ymm1, $src1:ymm2, $src2:ymm3, $imm:imm8 \
        | vpclmulqdq $dst:xmm1, $src1:xmm2, $src2:xmm3, $imm:imm8 \
        | vpclmulqdq $dst:ymm1, $src1:ymm2, $src2:ymm3, $imm:imm8 \
        | vpclmulqdq $dst:zmm1, $src1:zmm2, $src2:zmm3, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.WIG(src1) 44 /r(dst, src2) ib(imm) \
        | VEX.256.66.0F3A.WIG(src1) 44 /r(dst, src2) ib(imm) \
        | EVEX.128.66.0F3A.W0(src1) 44 /r(dst, src2) ib(imm) \
        | EVEX.256.66.0F3A.W0(src1) 44 /r(dst, src2) ib(imm) \
        | EVEX.512.66.0F3A.W0(src1) 44 /r(dst, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct VpclmulqdqRrri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
