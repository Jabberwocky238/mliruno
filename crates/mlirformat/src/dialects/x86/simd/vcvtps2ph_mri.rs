use super::*;

/// `vcvtps2ph`（内存、寄存器、立即数）
#[mlir::op(
    "x86.vcvtps2ph_mri",
    asmfmt = "vcvtps2ph $addr:m64, $src1:xmm2, $imm:imm8 \
        | vcvtps2ph $addr:m128, $src1:ymm2, $imm:imm8 \
        | vcvtps2ph $addr:m64 {k1}, $src1:xmm2, $imm:imm8 \
        | vcvtps2ph $addr:m128 {k1}, $src1:ymm2, $imm:imm8 \
        | vcvtps2ph $addr:m256 {k1}, $src1:zmm2, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.W0 1D /r(src1, addr) ib(imm) \
        | VEX.256.66.0F3A.W0 1D /r(src1, addr) ib(imm) \
        | EVEX.128.66.0F3A.W0 1D /r(src1, addr) ib(imm) \
        | EVEX.256.66.0F3A.W0 1D /r(src1, addr) ib(imm) \
        | EVEX.512.66.0F3A.W0 1D /r(src1, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtps2phMri {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub enc: EncVariant,
}
