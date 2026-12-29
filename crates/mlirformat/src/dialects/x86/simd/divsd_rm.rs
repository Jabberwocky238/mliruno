use super::*;

/// `divsd`（寄存器、内存）
#[mlir::op(
    "x86.divsd_rm",
    asmfmt = "divsd $dst:xmm1, $addr:m64",
    mcfmt = "F2 0F 5E /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct DivsdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
