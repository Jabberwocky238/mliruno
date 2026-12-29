use super::*;

/// `vbroadcasti64x4`（寄存器、内存）
#[mlir::op(
    "x86.vbroadcasti64x4_rm",
    asmfmt = "vbroadcasti64x4 $dst:zmm1 {k1}{z}, $addr:m256",
    mcfmt = "EVEX.512.66.0F38.W1 5B /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vbroadcasti64x4Rm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub zero: bool,
    #[dtype]
    pub dst: Vreg,
}
