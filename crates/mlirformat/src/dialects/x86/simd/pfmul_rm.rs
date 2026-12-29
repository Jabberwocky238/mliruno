use super::*;

/// `pfmul`（寄存器、内存）
#[mlir::op(
    "x86.pfmul_rm",
    asmfmt = "pfmul $dst:mm1, $addr:m64",
    mcfmt = "0F 0F /r({dst, src1}, addr) B4",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PfmulRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
