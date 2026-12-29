use super::*;

/// `vcmpsh`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vcmpsh_rrri",
    asmfmt = "vcmpsh $dst:k1 {k1}, $src1:xmm2, $src2:xmm3, $imm:imm8 {sae}",
    mcfmt = "EVEX.LIG.F3.0F3A.W0(src1) C2 /r(dst, src2) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VcmpshRrri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub imm: i64,
    pub rc: Rc,
    #[dtype]
    pub dst: Kreg,
}
