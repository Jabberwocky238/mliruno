use super::*;

/// `vfmaddcsh`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vfmaddcsh_rrr",
    asmfmt = "vfmaddcsh $dst:xmm1 {k1}{z}, $src2:xmm2, $src3:xmm3 {er}",
    mcfmt = "EVEX.128.F3.MAP6.W0(src2) 57 /r({dst, src1}, src3)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VfmaddcshRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub src3: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    #[dtype]
    pub dst: Vreg,
}
