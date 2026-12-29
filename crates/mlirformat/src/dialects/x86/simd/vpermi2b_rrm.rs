use super::*;

/// `vpermi2b`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vpermi2b_rrm",
    asmfmt = "vpermi2b $dst:xmm1 {k1}{z}, $src2:xmm2, $addr:m128 \
        | vpermi2b $dst:ymm1 {k1}{z}, $src2:ymm2, $addr:m256 \
        | vpermi2b $dst:zmm1 {k1}{z}, $src2:zmm2, $addr:m512",
    mcfmt = "EVEX.128.66.0F38.W0(src2) 75 /r({dst, src1}, addr) \
        | EVEX.256.66.0F38.W0(src2) 75 /r({dst, src1}, addr) \
        | EVEX.512.66.0F38.W0(src2) 75 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vpermi2bRrm {
    pub src1: ValueId,
    pub src2: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
