use super::*;

/// `vcmpsd`（掩码寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vcmpsd_krmi",
    asmfmt = "vcmpsd $dst:k1 {k1}, $src1:xmm2, $addr:m64, $imm:imm8",
    mcfmt = "EVEX.LIG.F2.0F.W1(src1) C2 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VcmpsdKrmi {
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
