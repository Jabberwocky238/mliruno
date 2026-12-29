use super::*;

/// `vbroadcastf32x8`（寄存器、内存）
#[mlir::op(
    "x86.vbroadcastf32x8_rm",
    asmfmt = "vbroadcastf32x8 $dst:zmm1 {k1}{z}, $addr:m256",
    mcfmt = "EVEX.512.66.0F38.W0 1B /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vbroadcastf32x8Rm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub zero: bool,
    #[dtype]
    pub dst: Vreg,
}
