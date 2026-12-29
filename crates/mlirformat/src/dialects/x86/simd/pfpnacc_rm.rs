use super::*;

/// `pfpnacc`（寄存器、内存）
#[mlir::op(
    "x86.pfpnacc_rm",
    asmfmt = "pfpnacc $dst:mm1, $addr:m64",
    mcfmt = "0F 0F /r({dst, src1}, addr) 8E",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PfpnaccRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
