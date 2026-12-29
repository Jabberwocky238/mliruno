use super::*;

/// `pmulhrw`（寄存器、内存）
#[mlir::op(
    "x86.pmulhrw_rm",
    asmfmt = "pmulhrw $dst:mm1, $addr:m64",
    mcfmt = "0F 0F /r({dst, src1}, addr) B7",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PmulhrwRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
