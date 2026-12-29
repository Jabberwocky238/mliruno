use super::*;

/// `vbcstnesh2ps`（寄存器、内存）
#[mlir::op(
    "x86.vbcstnesh2ps_rm",
    asmfmt = "vbcstnesh2ps $dst:xmm1, $addr:m16 \
        | vbcstnesh2ps $dst:ymm1, $addr:m16",
    mcfmt = "VEX.128.66.0F38.W0 B1 /r(dst, addr) \
        | VEX.256.66.0F38.W0 B1 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vbcstnesh2psRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
