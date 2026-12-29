use super::*;

/// `vfmsubadd132ph`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vfmsubadd132ph_rrm",
    asmfmt = "vfmsubadd132ph $dst:xmm1 {k1}{z}, $src2:xmm2, $addr:m128/m16bcst \
        | vfmsubadd132ph $dst:ymm1 {k1}{z}, $src2:ymm2, $addr:m256/m16bcst \
        | vfmsubadd132ph $dst:zmm1 {k1}{z}, $src2:zmm2, $addr:m512/m16bcst",
    mcfmt = "EVEX.128.66.MAP6.W0(src2) 97 /r({dst, src1}, addr) \
        | EVEX.256.66.MAP6.W0(src2) 97 /r({dst, src1}, addr) \
        | EVEX.512.66.MAP6.W0(src2) 97 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vfmsubadd132phRrm {
    pub src1: ValueId,
    pub src2: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub bcst: bool,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
