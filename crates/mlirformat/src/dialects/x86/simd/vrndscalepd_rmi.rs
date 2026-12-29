use super::*;

/// `vrndscalepd`（寄存器、内存、立即数）
#[mlir::op(
    "x86.vrndscalepd_rmi",
    asmfmt = "vrndscalepd $dst:xmm1 {k1}{z}, $addr:m128/m64bcst, $imm:imm8 \
        | vrndscalepd $dst:ymm1 {k1}{z}, $addr:m256/m64bcst, $imm:imm8 \
        | vrndscalepd $dst:zmm1 {k1}{z}, $addr:m512/m64bcst, $imm:imm8",
    mcfmt = "EVEX.128.66.0F3A.W1 09 /r(dst, addr) ib(imm) \
        | EVEX.256.66.0F3A.W1 09 /r(dst, addr) ib(imm) \
        | EVEX.512.66.0F3A.W1 09 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VrndscalepdRmi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub bcst: bool,
    pub imm: i64,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
