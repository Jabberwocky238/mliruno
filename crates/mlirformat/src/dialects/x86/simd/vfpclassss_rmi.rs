use super::*;

/// `vfpclassss`（寄存器、内存、立即数）
#[mlir::op(
    "x86.vfpclassss_rmi",
    asmfmt = "vfpclassss $dst:k1 {k1}, $addr:m32, $imm:imm8",
    mcfmt = "EVEX.LIG.66.0F3A.W0 67 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VfpclassssRmi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub dst: Kreg,
}
