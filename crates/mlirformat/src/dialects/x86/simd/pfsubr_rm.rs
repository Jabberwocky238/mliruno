use super::*;

/// `pfsubr`（寄存器、内存）
#[mlir::op(
    "x86.pfsubr_rm",
    asmfmt = "pfsubr $dst:mm1, $addr:m64",
    mcfmt = "0F 0F /r({dst, src1}, addr) AA",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PfsubrRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
