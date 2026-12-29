use super::*;

/// `vbcstnebf162ps`（寄存器、内存）
#[mlir::op(
    "x86.vbcstnebf162ps_rm",
    asmfmt = "vbcstnebf162ps $dst:xmm1, $addr:m16 \
        | vbcstnebf162ps $dst:ymm1, $addr:m16",
    mcfmt = "VEX.128.F3.0F38.W0 B1 /r(dst, addr) \
        | VEX.256.F3.0F38.W0 B1 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vbcstnebf162psRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
