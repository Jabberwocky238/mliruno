use super::*;

/// `vfpclasssh`（寄存器、内存、立即数）
#[mlir::op(
    "x86.vfpclasssh_rmi",
    asmfmt = "vfpclasssh $dst:k1 {k1}, $addr:m16, $imm:imm8",
    mcfmt = "EVEX.128.0F3A.W0 67 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VfpclassshRmi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub dst: Kreg,
}
