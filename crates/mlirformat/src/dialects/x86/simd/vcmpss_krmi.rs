use super::*;

/// `vcmpss`（掩码寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vcmpss_krmi",
    asmfmt = "vcmpss $dst:k1 {k1}, $src1:xmm2, $addr:m32, $imm:imm8",
    mcfmt = "EVEX.LIG.F3.0F.W0(src1) C2 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VcmpssKrmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub dst: Kreg,
}
