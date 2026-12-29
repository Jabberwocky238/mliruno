use super::*;

/// `vpclmulqdq`（寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vpclmulqdq_rrmi",
    asmfmt = "vpclmulqdq $dst:xmm1, $src1:xmm2, $addr:m128, $imm:imm8 \
        | vpclmulqdq $dst:ymm1, $src1:ymm2, $addr:m256, $imm:imm8 \
        | vpclmulqdq $dst:xmm1, $src1:xmm2, $addr:m128, $imm:imm8 \
        | vpclmulqdq $dst:ymm1, $src1:ymm2, $addr:m256, $imm:imm8 \
        | vpclmulqdq $dst:zmm1, $src1:zmm2, $addr:m512, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.WIG(src1) 44 /r(dst, addr) ib(imm) \
        | VEX.256.66.0F3A.WIG(src1) 44 /r(dst, addr) ib(imm) \
        | EVEX.128.66.0F3A.W0(src1) 44 /r(dst, addr) ib(imm) \
        | EVEX.256.66.0F3A.W0(src1) 44 /r(dst, addr) ib(imm) \
        | EVEX.512.66.0F3A.W0(src1) 44 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpclmulqdqRrmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
