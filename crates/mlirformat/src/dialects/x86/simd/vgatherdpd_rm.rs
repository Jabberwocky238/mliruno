use super::*;

/// `vgatherdpd`（寄存器、内存）
#[mlir::op(
    "x86.vgatherdpd_rm",
    asmfmt = "vgatherdpd $dst:xmm1 {k1}, $addr:vm64x \
        | vgatherdpd $dst:ymm1 {k1}, $addr:vm64x \
        | vgatherdpd $dst:zmm1 {k1}, $addr:vm64y",
    mcfmt = "EVEX.128.66.0F38.W1 92 /r({dst, src1}, addr) \
        | EVEX.256.66.0F38.W1 92 /r({dst, src1}, addr) \
        | EVEX.512.66.0F38.W1 92 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VgatherdpdRm {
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
