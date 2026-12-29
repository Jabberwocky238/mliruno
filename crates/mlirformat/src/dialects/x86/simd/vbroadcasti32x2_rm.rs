use super::*;

/// `vbroadcasti32x2`（寄存器、内存）
#[mlir::op(
    "x86.vbroadcasti32x2_rm",
    asmfmt = "vbroadcasti32x2 $dst:xmm1 {k1}{z}, $addr:m64 \
        | vbroadcasti32x2 $dst:ymm1 {k1}{z}, $addr:m64 \
        | vbroadcasti32x2 $dst:zmm1 {k1}{z}, $addr:m64",
    mcfmt = "EVEX.128.66.0F38.W0 59 /r(dst, addr) \
        | EVEX.256.66.0F38.W0 59 /r(dst, addr) \
        | EVEX.512.66.0F38.W0 59 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vbroadcasti32x2Rm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
