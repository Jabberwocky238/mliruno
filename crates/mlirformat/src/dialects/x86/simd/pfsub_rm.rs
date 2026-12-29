use super::*;

/// `pfsub`（寄存器、内存）
#[mlir::op(
    "x86.pfsub_rm",
    asmfmt = "pfsub $dst:mm1, $addr:m64",
    mcfmt = "0F 0F /r({dst, src1}, addr) 9A",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PfsubRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
