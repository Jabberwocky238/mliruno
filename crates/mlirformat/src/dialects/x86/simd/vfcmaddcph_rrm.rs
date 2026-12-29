use super::*;

/// `vfcmaddcph`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vfcmaddcph_rrm",
    asmfmt = "vfcmaddcph $dst:xmm1 {k1}{z}, $src2:xmm2, $addr:m128/m32bcst \
        | vfcmaddcph $dst:ymm1 {k1}{z}, $src2:ymm2, $addr:m256/m32bcst \
        | vfcmaddcph $dst:zmm1 {k1}{z}, $src2:zmm2, $addr:m512/m32bcst",
    mcfmt = "EVEX.128.F2.MAP6.W0(src2) 56 /r({dst, src1}, addr) \
        | EVEX.256.F2.MAP6.W0(src2) 56 /r({dst, src1}, addr) \
        | EVEX.512.F2.MAP6.W0(src2) 56 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VfcmaddcphRrm {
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
