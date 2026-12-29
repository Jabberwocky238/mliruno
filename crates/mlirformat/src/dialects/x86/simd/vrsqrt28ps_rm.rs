use super::*;

/// `vrsqrt28ps`（寄存器、内存）
#[mlir::op(
    "x86.vrsqrt28ps_rm",
    asmfmt = "vrsqrt28ps $dst:zmm1 {k1}{z}, $addr:m512/m32bcst",
    mcfmt = "EVEX.512.66.0F38.W0 CC /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vrsqrt28psRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub bcst: bool,
    pub zero: bool,
    #[dtype]
    pub dst: Vreg,
}
