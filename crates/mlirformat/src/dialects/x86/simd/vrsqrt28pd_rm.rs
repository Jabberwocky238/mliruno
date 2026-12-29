use super::*;

/// `vrsqrt28pd`（寄存器、内存）
#[mlir::op(
    "x86.vrsqrt28pd_rm",
    asmfmt = "vrsqrt28pd $dst:zmm1 {k1}{z}, $addr:m512/m64bcst",
    mcfmt = "EVEX.512.66.0F38.W1 CC /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vrsqrt28pdRm {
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
