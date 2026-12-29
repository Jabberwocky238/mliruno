use super::*;

/// `vfpclasssd`（寄存器、内存、立即数）
#[mlir::op(
    "x86.vfpclasssd_rmi",
    asmfmt = "vfpclasssd $dst:k1 {k1}, $addr:m64, $imm:imm8",
    mcfmt = "EVEX.LIG.66.0F3A.W1 67 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VfpclasssdRmi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub dst: Kreg,
}
