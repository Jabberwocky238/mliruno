use super::*;

/// `vgatherdps`（寄存器、内存）
#[mlir::op(
    "x86.vgatherdps_rm",
    asmfmt = "vgatherdps $dst:xmm1 {k1}, $addr:vm32x \
        | vgatherdps $dst:ymm1 {k1}, $addr:vm32y \
        | vgatherdps $dst:zmm1 {k1}, $addr:vm32z",
    mcfmt = "EVEX.128.66.0F38.W0 92 /r({dst, src1}, addr) \
        | EVEX.256.66.0F38.W0 92 /r({dst, src1}, addr) \
        | EVEX.512.66.0F38.W0 92 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VgatherdpsRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
    #[dtype]
    pub mask_out: Kreg,
}
