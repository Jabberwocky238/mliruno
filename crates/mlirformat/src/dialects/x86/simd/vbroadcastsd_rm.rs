use super::*;

/// `vbroadcastsd`（寄存器、内存）
#[mlir::op(
    "x86.vbroadcastsd_rm",
    asmfmt = "vbroadcastsd $dst:ymm1, $addr:m64 \
        | vbroadcastsd $dst:ymm1 {k1}{z}, $addr:m64 \
        | vbroadcastsd $dst:zmm1 {k1}{z}, $addr:m64",
    mcfmt = "VEX.256.66.0F38.W0 19 /r(dst, addr) \
        | EVEX.256.66.0F38.W1 19 /r(dst, addr) \
        | EVEX.512.66.0F38.W1 19 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VbroadcastsdRm {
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
