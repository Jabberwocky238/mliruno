use super::*;

/// `vfnmadd132sh`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vfnmadd132sh_rrr",
    asmfmt = "vfnmadd132sh $dst:xmm1 {k1}{z}, $src2:xmm2, $src3:xmm3 {er}",
    mcfmt = "EVEX.LIG.66.MAP6.W0(src2) 9D /r({dst, src1}, src3)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vfnmadd132shRrr {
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
