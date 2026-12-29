use super::*;

/// `minsd`（寄存器、内存）
#[mlir::op(
    "x86.minsd_rm",
    asmfmt = "minsd $dst:xmm1, $addr:m64",
    mcfmt = "F2 0F 5D /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MinsdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
