use super::*;

/// `pfrsqit1`（寄存器、内存）
#[mlir::op(
    "x86.pfrsqit1_rm",
    asmfmt = "pfrsqit1 $dst:mm1, $addr:m64",
    mcfmt = "0F 0F /r({dst, src1}, addr) A7",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Pfrsqit1Rm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
