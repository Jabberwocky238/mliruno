use super::*;

/// `vrcp28pd`（寄存器、内存）
#[mlir::op(
    "x86.vrcp28pd_rm",
    asmfmt = "vrcp28pd $dst:zmm1 {k1}{z}, $addr:m512/m64bcst",
    mcfmt = "EVEX.512.66.0F38.W1 CA /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vrcp28pdRm {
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
