use super::*;

/// `pfcmpge`（寄存器、内存）
#[mlir::op(
    "x86.pfcmpge_rm",
    asmfmt = "pfcmpge $dst:mm1, $addr:m64",
    mcfmt = "0F 0F /r({dst, src1}, addr) 90",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PfcmpgeRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
