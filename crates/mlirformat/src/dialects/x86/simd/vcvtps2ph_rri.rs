use super::*;

/// `vcvtps2ph`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vcvtps2ph_rri",
    asmfmt = "vcvtps2ph $dst:xmm1, $src1:xmm2, $imm:imm8 \
        | vcvtps2ph $dst:xmm1, $src1:ymm2, $imm:imm8 \
        | vcvtps2ph $dst:xmm1 {k1}{z}, $src1:xmm2, $imm:imm8 \
        | vcvtps2ph $dst:xmm1 {k1}{z}, $src1:ymm2, $imm:imm8 \
        | vcvtps2ph $dst:ymm1 {k1}{z}, $src1:zmm2, $imm:imm8 {sae}",
    mcfmt = "VEX.128.66.0F3A.W0 1D /r(src1, dst) ib(imm) \
        | VEX.256.66.0F3A.W0 1D /r(src1, dst) ib(imm) \
        | EVEX.128.66.0F3A.W0 1D /r(src1, dst) ib(imm) \
        | EVEX.256.66.0F3A.W0 1D /r(src1, dst) ib(imm) \
        | EVEX.512.66.0F3A.W0 1D /r(src1, dst) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtps2phRri {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub imm: i64,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
