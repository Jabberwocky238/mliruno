use super::*;

/// `vpdpbssds`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vpdpbssds_rrm",
    asmfmt = "vpdpbssds $dst:xmm1, $src2:xmm2, $addr:m128 \
        | vpdpbssds $dst:ymm1, $src2:ymm2, $addr:m256 \
        | vpdpbssds $dst:xmm1 {k1}{z}, $src2:xmm2, $addr:m128/m32bcst \
        | vpdpbssds $dst:ymm1 {k1}{z}, $src2:ymm2, $addr:m256/m32bcst \
        | vpdpbssds $dst:zmm1 {k1}{z}, $src2:zmm2, $addr:m512/m32bcst",
    mcfmt = "VEX.128.F2.0F38.W0(src2) 51 /r({dst, src1}, addr) \
        | VEX.256.F2.0F38.W0(src2) 51 /r({dst, src1}, addr) \
        | EVEX.128.F2.0F38.W0(src2) 51 /r({dst, src1}, addr) \
        | EVEX.256.F2.0F38.W0(src2) 51 /r({dst, src1}, addr) \
        | EVEX.512.F2.0F38.W0(src2) 51 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpdpbssdsRrm {
    pub src1: ValueId,
    pub src2: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub bcst: bool,
    pub msize: u16,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
