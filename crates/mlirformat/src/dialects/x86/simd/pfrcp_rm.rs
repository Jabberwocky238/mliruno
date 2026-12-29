use super::*;

/// `pfrcp`（寄存器、内存）
#[mlir::op(
    "x86.pfrcp_rm",
    asmfmt = "pfrcp $dst:mm1, $addr:m64",
    mcfmt = "0F 0F /r(dst, addr) 96",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PfrcpRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
