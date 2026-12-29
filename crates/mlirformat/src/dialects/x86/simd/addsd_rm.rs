use super::*;

/// `addsd`（寄存器、内存）
#[mlir::op(
    "x86.addsd_rm",
    asmfmt = "addsd $dst:xmm1, $addr:m64",
    mcfmt = "F2 0F 58 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AddsdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
