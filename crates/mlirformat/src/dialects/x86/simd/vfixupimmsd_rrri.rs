use super::*;

/// `vfixupimmsd`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vfixupimmsd_rrri",
    asmfmt = "vfixupimmsd $dst:xmm1 {k1}{z}, $src2:xmm2, $src3:xmm3, $imm:imm8 {sae}",
    mcfmt = "EVEX.LIG.66.0F3A.W1(src2) 55 /r({dst, src1}, src3) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VfixupimmsdRrri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub src3: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub imm: i64,
    pub zero: bool,
    pub rc: Rc,
    #[dtype]
    pub dst: Vreg,
}
