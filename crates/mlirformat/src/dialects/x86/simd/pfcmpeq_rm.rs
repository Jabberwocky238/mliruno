use super::*;

/// `pfcmpeq`（寄存器、内存）
#[mlir::op(
    "x86.pfcmpeq_rm",
    asmfmt = "pfcmpeq $dst:mm1, $addr:m64",
    mcfmt = "0F 0F /r({dst, src1}, addr) B0",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PfcmpeqRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
