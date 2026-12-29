use super::*;

/// `vrcp14sd`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vrcp14sd_rrm",
    asmfmt = "vrcp14sd $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m64",
    mcfmt = "EVEX.LIG.66.0F38.W1(src1) 4D /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vrcp14sdRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub zero: bool,
    #[dtype]
    pub dst: Vreg,
}
