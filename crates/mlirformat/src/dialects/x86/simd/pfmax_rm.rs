use super::*;

/// `pfmax`（寄存器、内存）
#[mlir::op(
    "x86.pfmax_rm",
    asmfmt = "pfmax $dst:mm1, $addr:m64",
    mcfmt = "0F 0F /r({dst, src1}, addr) A4",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PfmaxRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
