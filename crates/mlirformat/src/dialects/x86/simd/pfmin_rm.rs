use super::*;

/// `pfmin`（寄存器、内存）
#[mlir::op(
    "x86.pfmin_rm",
    asmfmt = "pfmin $dst:mm1, $addr:m64",
    mcfmt = "0F 0F /r({dst, src1}, addr) 94",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PfminRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
