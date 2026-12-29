use super::*;

/// `vpdpwssd`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vpdpwssd_rrm",
    asmfmt = "{vex} vpdpwssd $dst:xmm1, $src2:xmm2, $addr:m128 \
        | {vex} vpdpwssd $dst:ymm1, $src2:ymm2, $addr:m256 \
        | vpdpwssd $dst:xmm1 {k1}{z}, $src2:xmm2, $addr:m128/m32bcst \
        | vpdpwssd $dst:ymm1 {k1}{z}, $src2:ymm2, $addr:m256/m32bcst \
        | vpdpwssd $dst:zmm1 {k1}{z}, $src2:zmm2, $addr:m512/m32bcst",
    mcfmt = "VEX.128.66.0F38.W0(src2) 52 /r({dst, src1}, addr) \
        | VEX.256.66.0F38.W0(src2) 52 /r({dst, src1}, addr) \
        | EVEX.128.66.0F38.W0(src2) 52 /r({dst, src1}, addr) \
        | EVEX.256.66.0F38.W0(src2) 52 /r({dst, src1}, addr) \
        | EVEX.512.66.0F38.W0(src2) 52 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpdpwssdRrm {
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
