use super::*;

/// `vpdpwuuds`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vpdpwuuds_rrm",
    asmfmt = "vpdpwuuds $dst:xmm1, $src2:xmm2, $addr:m128 \
        | vpdpwuuds $dst:ymm1, $src2:ymm2, $addr:m256 \
        | vpdpwuuds $dst:xmm1 {k1}{z}, $src2:xmm2, $addr:m128/m32bcst \
        | vpdpwuuds $dst:ymm1 {k1}{z}, $src2:ymm2, $addr:m256/m32bcst \
        | vpdpwuuds $dst:zmm1 {k1}{z}, $src2:zmm2, $addr:m512/m32bcst",
    mcfmt = "VEX.128.0F38.W0(src2) D3 /r({dst, src1}, addr) \
        | VEX.256.0F38.W0(src2) D3 /r({dst, src1}, addr) \
        | EVEX.128.0F38.W0(src2) D3 /r({dst, src1}, addr) \
        | EVEX.256.0F38.W0(src2) D3 /r({dst, src1}, addr) \
        | EVEX.512.0F38.W0(src2) D3 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpdpwuudsRrm {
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
