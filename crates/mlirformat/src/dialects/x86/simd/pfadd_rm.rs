use super::*;

/// `pfadd`（寄存器、内存）
#[mlir::op(
    "x86.pfadd_rm",
    asmfmt = "pfadd $dst:mm1, $addr:m64",
    mcfmt = "0F 0F /r({dst, src1}, addr) 9E",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PfaddRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
