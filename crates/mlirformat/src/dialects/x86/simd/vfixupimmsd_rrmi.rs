use super::*;

/// `vfixupimmsd`（寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vfixupimmsd_rrmi",
    asmfmt = "vfixupimmsd $dst:xmm1 {k1}{z}, $src2:xmm2, $addr:m64, $imm:imm8",
    mcfmt = "EVEX.LIG.66.0F3A.W1(src2) 55 /r({dst, src1}, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VfixupimmsdRrmi {
    pub src1: ValueId,
    pub src2: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub zero: bool,
    #[dtype]
    pub dst: Vreg,
}
