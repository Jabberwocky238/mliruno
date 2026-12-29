use super::*;

/// `vscatterqpd`（内存、寄存器）
#[mlir::op(
    "x86.vscatterqpd_mr",
    asmfmt = "vscatterqpd $addr:vm64x {k1}, $src1:xmm2 \
        | vscatterqpd $addr:vm64y {k1}, $src1:ymm2 \
        | vscatterqpd $addr:vm64z {k1}, $src1:zmm2",
    mcfmt = "EVEX.128.66.0F38.W1 A3 /r(src1, addr) \
        | EVEX.256.66.0F38.W1 A3 /r(src1, addr) \
        | EVEX.512.66.0F38.W1 A3 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VscatterqpdMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub mask_out: Kreg,
}
