use super::*;

/// `cmpsd`（寄存器、内存、立即数）
#[mlir::op(
    "x86.cmpsd_rmi",
    asmfmt = "cmpsd $dst:xmm1, $addr:m64, $imm:imm8",
    mcfmt = "F2 0F C2 /r({dst, src1}, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CmpsdRmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
