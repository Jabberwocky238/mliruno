use super::*;

/// `pfcmpgt`（寄存器、内存）
#[mlir::op(
    "x86.pfcmpgt_rm",
    asmfmt = "pfcmpgt $dst:mm1, $addr:m64",
    mcfmt = "0F 0F /r({dst, src1}, addr) A0",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PfcmpgtRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
